use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;

const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 15000;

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
        w: [[0.0f64; 6]; COUNT],
    }
}

fn genome_from_seed(seed: u64) -> Genome {
    let mut g = genome_zero();
    let mut x = seed ^ 0x9E3779B97F4A7C15u64;
    for r in 0..COUNT {
        for k in 0..6 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let v = ((x as f64) / (u64::MAX as f64)) * 2.0 - 1.0;
            g.w[r][k] = v;
        }
    }
    g
}

fn genome_mutate(base: &Genome, seed: u64, scale: f64) -> Genome {
    let mut g = base.clone();
    let mut x = seed ^ 0xD1B54A32D192ED03u64;
    for r in 0..COUNT {
        for k in 0..6 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let v = ((x as f64) / (u64::MAX as f64)) * 2.0 - 1.0;
            g.w[r][k] += v * scale;
            if g.w[r][k] > 5.0 {
                g.w[r][k] = 5.0;
            }
            if g.w[r][k] < -5.0 {
                g.w[r][k] = -5.0;
            }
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
    let self_bias = 1.0;
    let w = g.w[r];
    w[0] * 0.1
        + w[1] * asked
        + w[2] * reg_match
        + w[3] * probe_val
        + w[4] * novelty
        + w[5] * self_bias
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
    let mut info_quality = 0.0f64;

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
            let mut probe_val = 0.0f64;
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
    let mut total_q = 0.0f64;
    let mut paths = std::collections::HashSet::new();
    let mut diff_from_base = 0i32;
    for &s in seeds {
        let (pb, _vb, _qb) = run(s, g, false);
        let (pg, _vg, qg) = run(s, g, use_genome);
        total_q += qg;
        paths.insert(pg);
        if pg != pb {
            diff_from_base += 1;
        }
    }
    let diversity = paths.len() as f64;
    (total_q, diversity, diff_from_base)
}

fn main() {
    let seeds = [1u64, 7, 21, 42, 69, 123, 256, 777];
    let eval_seeds = [1u64, 7, 21, 42, 69, 123, 256, 777, 1024, 1337];

    let mut out = String::new();
    out.push_str("=== AUTONOMY GEN0: own impulse (without orders) ===\n");
    out.push_str("Fitness: experience quality + diversity + difference vs base\n\n");

    let g0 = genome_zero();
    let (bq, bd, bdiff) = fitness(&g0, false, &seeds);
    out.push_str(&format!(
        "BASE loom_only q={:.2} div={:.0} diff={}\n",
        bq, bd, bdiff
    ));

    let mut best_g = g0.clone();
    let mut best_fit = -1e18f64;
    let mut best_q = 0.0f64;
    let mut best_div = 0.0f64;
    let mut best_diff = 0i32;

    let trials = 60usize;
    for i in 0..trials {
        let g = if i == 0 {
            genome_zero()
        } else {
            genome_from_seed(1000 + i as u64)
        };
        let g = genome_mutate(&g, 5000 + i as u64 * 17, 0.8);
        let (q, div, diff) = fitness(&g, true, &seeds);
        let fit = q + div * 5.0 + (diff as f64) * 20.0;
        if fit > best_fit {
            best_fit = fit;
            best_g = g;
            best_q = q;
            best_div = div;
            best_diff = diff;
        }
        if i % 15 == 0 {
            out.push_str(&format!(
                "trial {:>2} q={:.2} div={:.0} diff={} fit={:.2}\n",
                i, q, div, diff, fit
            ));
        }
    }

    out.push_str(&format!(
        "\nBEST q={:.2} div={:.0} diff={} fit={:.2}\n",
        best_q, best_div, best_diff, best_fit
    ));

    let (eq, ed, ediff) = fitness(&best_g, true, &eval_seeds);
    let (ebq, ebd, ebdiff) = fitness(&g0, false, &eval_seeds);
    out.push_str(&format!(
        "EVAL base q={:.2} div={:.0} diff={} | best q={:.2} div={:.0} diff={}\n",
        ebq, ebd, ebdiff, eq, ed, ediff
    ));

    for &s in &eval_seeds {
        let (pb, vb, _qb) = run(s, &g0, false);
        let (pg, vg, _qg) = run(s, &best_g, true);
        out.push_str(&format!(
            "seed={} changed={} loom(l{} k{} b{} s{} ba{}) auto(l{} k{} b{} s{} ba{})\n",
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

    let mut gj = String::from("[\n");
    for r in 0..COUNT {
        gj.push('[');
        for k in 0..6 {
            gj.push_str(&format!("{:.6}", best_g.w[r][k]));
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
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let _ = fs::write(Path::new("../../runs/autonoma_genome0.txt"), gj);
    let _ = fs::write(Path::new("../../runs/autonoma_gen0.txt"), &out);
    print!("{}", out);
}
