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
#[derive(Clone)]
struct Genome {
    w: [[f64; 6]; COUNT],
}
fn genome_zero() -> Genome {
    Genome {
        w: [[0.0; 6]; COUNT],
    }
}
fn rnd(x: &mut u64) -> f64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    ((*x as f64) / (u64::MAX as f64)) * 2.0 - 1.0
}
fn genome_rand(seed: u64) -> Genome {
    let mut g = genome_zero();
    let mut x = seed ^ 0x9E3779B97F4A7C15;
    for r in 0..COUNT {
        for k in 0..6 {
            g.w[r][k] = rnd(&mut x);
        }
    }
    g
}
fn genome_mut(base: &Genome, seed: u64, scale: f64) -> Genome {
    let mut g = base.clone();
    let mut x = seed ^ 0xD1B54A32D192ED03;
    for r in 0..COUNT {
        for k in 0..6 {
            g.w[r][k] = (g.w[r][k] + rnd(&mut x) * scale).clamp(-5.0, 5.0);
        }
    }
    g
}
fn genome_score(
    g: &Genome,
    room: Room,
    world_minute: u64,
    asked_count: &[f64; COUNT],
    asked_when: &[[f64; PARTS]; COUNT],
    last_visit: &[u64; COUNT],
    probe_val: f64,
) -> f64 {
    let r = room.index();
    let reg = regime(world_minute);
    let reg_match = 1.0 - (reg - (r as f64 / COUNT as f64)).abs() / (PARTS as f64);
    let asked = (asked_when[r][part_of_day(world_minute)] / (asked_count[r] + 1.0)).min(5.0);
    let novelty = ((world_minute.saturating_sub(last_visit[r])) as f64 / 500.0).min(5.0);
    let w = g.w[r];
    w[0] * 0.1 + w[1] * asked + w[2] * reg_match + w[3] * probe_val + w[4] * novelty + w[5] * 1.0
}
fn run(seed: u64, g: &Genome, use_genome: bool) -> (u64, [usize; COUNT], f64) {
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
    let mut path_sig: u64 = 1469598103934665603u64 ^ ((seed as u64) << 32);
    let mut info_quality = 0.0;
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
                            info_quality += (1.0 - err.min(1.0))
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
            let mut probe_val = 0.0;
            if let Some(p) = &probe {
                if let Some(note) = notes[c] {
                    if world.minute - note.when <= HORIZON {
                        let pt = view(world.minute, seen.daylight, seen.outside, note, cand);
                        let g = p.guess(&pt);
                        probe_val = g;
                        score += g * 0.01;
                    }
                }
            }
            if use_genome {
                score += genome_score(
                    g,
                    cand,
                    world.minute,
                    &asked_count,
                    &asked_when,
                    &last_visit,
                    probe_val,
                );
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
    (path_sig, visits, info_quality)
}
fn fitness(g: &Genome, use_genome: bool, seeds: &[u64]) -> (f64, f64, i32) {
    let mut tq = 0.0;
    let mut paths = std::collections::HashSet::new();
    let mut diff = 0i32;
    for &s in seeds {
        let (pb, _, _) = run(s, g, false);
        let (pg, _, qg) = run(s, g, use_genome);
        tq += qg;
        paths.insert(pg);
        if pg != pb {
            diff += 1;
        }
    }
    (tq, paths.len() as f64, diff)
}
fn fit_score(q: f64, div: f64, diff: i32) -> f64 {
    q + div * 5.0 + (diff as f64) * 30.0
}
fn save_genome(path: &str, g: &Genome) {
    let mut gj = String::from("[\n");
    for r in 0..COUNT {
        gj.push('[');
        for k in 0..6 {
            gj.push_str(&format!("{:.6}", g.w[r][k]));
            if k < 5 {
                gj.push(',');
            }
        }
        gj.push(']');
        if r < COUNT - 1 {
            gj.push(',');
        }
        gj.push('\n');
    }
    gj.push(']');
    let _ = fs::write(path, gj);
}
fn main() {
    let seeds = [1u64, 42, 123];
    let eval_seeds = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337];
    let gpath = "../../runs/autonoma_genome_loop.txt";
    let fpath = "../../runs/autonoma_loop.txt";
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let mut g = if let Ok(s) = fs::read_to_string(gpath) {
        let mut rows: Vec<Vec<f64>> = Vec::new();
        let mut cur: Vec<f64> = Vec::new();
        let mut num = String::new();
        for ch in s.chars() {
            if ch == '-' || ch == '.' || ch.is_ascii_digit() {
                num.push(ch);
            } else if !num.is_empty() {
                if let Ok(v) = num.parse() {
                    cur.push(v);
                }
                num.clear();
                if cur.len() == 6 {
                    rows.push(cur.clone());
                    cur.clear();
                }
            }
        }
        if rows.len() == COUNT {
            let mut gg = genome_zero();
            for r in 0..COUNT {
                for k in 0..6 {
                    gg.w[r][k] = rows[r][k];
                }
            }
            gg
        } else {
            genome_rand(999)
        }
    } else {
        genome_rand(999)
    };
    let (bq, bd, bdiff) = fitness(&g, true, &seeds);
    let mut best_fit = fit_score(bq, bd, bdiff);
    let mut out = String::new();
    out.push_str("=== AUTONOMY LOOP2: self-adjustment from own results ===\n");
    out.push_str(&format!(
        "START q={:.2} div={:.0} diff={} fit={:.2}\n",
        bq, bd, bdiff, best_fit
    ));
    for gen in 0..5usize {
        let mut gen_best = g.clone();
        let mut gen_fit = best_fit;
        for i in 0..10usize {
            let cand = genome_mut(&g, (gen as u64) * 1000 + i as u64 * 17 + 7, 0.7);
            let (q, div, diff) = fitness(&cand, true, &seeds);
            let fs = fit_score(q, div, diff);
            if fs > gen_fit {
                gen_fit = fs;
                gen_best = cand;
            }
        }
        if gen_fit > best_fit {
            best_fit = gen_fit;
        }
        g = gen_best;
        let (q, div, diff) = fitness(&g, true, &seeds);
        out.push_str(&format!(
            "gen {} q={:.2} div={:.0} diff={} fit={:.2}\n",
            gen,
            q,
            div,
            diff,
            fit_score(q, div, diff)
        ));
        save_genome(gpath, &g);
    }
    let g0 = genome_zero();
    let (eq, ed, ediff) = fitness(&g, true, &eval_seeds);
    let (ebq, ebd, ebdiff) = fitness(&g0, false, &eval_seeds);
    out.push_str(&format!(
        "EVAL base q={:.2} div={:.0} diff={} | self q={:.2} div={:.0} diff={}\n",
        ebq, ebd, ebdiff, eq, ed, ediff
    ));
    for &s in &eval_seeds {
        let (pb, vb, _) = run(s, &g0, false);
        let (pg, vg, _) = run(s, &g, true);
        out.push_str(&format!(
            "seed={} changed={} l{}k{}b{}s{}ba{} -> l{}k{}b{}s{}ba{}\n",
            s,
            pb != pg || vb != vg,
            vb[Room::Living.index()],
            vb[Room::Kitchen.index()],
            vb[Room::Bedroom.index()],
            vb[Room::Study.index()],
            vb[Room::Bath.index()],
            vg[Room::Living.index()],
            vg[Room::Kitchen.index()],
            vg[Room::Bedroom.index()],
            vg[Room::Study.index()],
            vg[Room::Bath.index()]
        ));
    }
    out.push_str("NOTE: self-adjustment from own results. No consciousness; step toward self-modification.\n");
    save_genome(gpath, &g);
    let _ = fs::write(fpath, &out);
    print!("{}", out);
}
