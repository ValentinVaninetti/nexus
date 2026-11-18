use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;
const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 900;
const MEM_PATH: &str = "../../runs/persistent_memory.txt";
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
fn load_crystal_pool() -> Vec<usize> {
    if let Ok(s) = fs::read_to_string(Path::new("../../runs/trace_crystals.json")) {
        let mut ids = Vec::new();
        let mut depth = 0i32;
        let mut in_item = false;
        let mut steps = 0usize;
        let mut idx = 0usize;
        for ch in s.chars() {
            if ch == '[' {
                depth += 1;
                if depth == 2 {
                    in_item = true;
                    steps = 0;
                }
                if depth == 3 && in_item {
                    steps += 1;
                }
            } else if ch == ']' {
                if depth == 2 && in_item {
                    ids.push(idx * 7 + steps.min(6));
                    idx += 1;
                    in_item = false;
                }
                depth -= 1;
            }
        }
        if !ids.is_empty() {
            return ids;
        }
    }
    (0..92).map(|i| i * 7 + 3).collect()
}
#[derive(Clone)]
struct Genome {
    ops: Vec<usize>,
    w: [f64; COUNT],
    stepw: [f64; COUNT],
}
fn g0(pool: &[usize]) -> Genome {
    let mut ops = Vec::new();
    for i in (0..pool.len())
        .step_by(9.max(pool.len() / 10).max(1))
        .take(10)
    {
        ops.push(pool[i]);
    }
    Genome {
        ops,
        w: [0.0; COUNT],
        stepw: [0.0; COUNT],
    }
}
fn g_rnd(pool: &[usize], seed: u64) -> Genome {
    let mut x = seed ^ 0xA551;
    let mut ops = Vec::new();
    let k = 8 + ((rnd(&mut x) * 0.5 + 0.5) * 6.0) as usize;
    for _ in 0..k {
        ops.push(pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()]);
    }
    let mut w = [0.0; COUNT];
    let mut sw = [0.0; COUNT];
    for i in 0..COUNT {
        w[i] = rnd(&mut x) * 6.0;
        sw[i] = rnd(&mut x) * 2.5;
    }
    Genome { ops, w, stepw: sw }
}
fn g_mut(b: &Genome, pool: &[usize], seed: u64) -> Genome {
    let mut x = seed ^ 0xC3D3;
    let mut g = b.clone();
    if !g.ops.is_empty() {
        let i = ((rnd(&mut x) * 0.5 + 0.5) * (g.ops.len() as f64)) as usize % g.ops.len();
        if rnd(&mut x) > 0.4 {
            g.ops[i] =
                pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()];
        } else {
            g.ops.remove(i);
        }
    }
    if rnd(&mut x) > 0.3 && g.ops.len() < 16 {
        g.ops
            .push(pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()]);
    }
    for i in 0..COUNT {
        g.w[i] = (g.w[i] + rnd(&mut x) * 1.4).clamp(-12.0, 12.0);
        g.stepw[i] = (g.stepw[i] + rnd(&mut x) * 0.9).clamp(-5.0, 5.0);
    }
    g
}
fn arbiter_bias(
    g: &Genome,
    room: Room,
    step: usize,
    last_visit: &[u64; COUNT],
    visit_ct: &[usize; COUNT],
    recent: &VecDeque<usize>,
    surprise: f64,
    goal_bias: &[f64; COUNT],
) -> f64 {
    if g.ops.is_empty() {
        return 0.0;
    }
    let nc = g.ops.len().max(1);
    let mut hit = 0.0;
    for &op in &g.ops {
        let sig = (step as u64)
            .wrapping_add((room.index() as u64).wrapping_mul(1315423911))
            .wrapping_add((op as u64).wrapping_mul(1000000009));
        if (sig as usize) % nc == (op % nc) {
            hit += 1.0;
        }
    }
    if hit <= 0.0 {
        return 0.0;
    }
    let r = room.index();
    let novelty = ((step as u64).saturating_sub(last_visit[r])) as f64 / 80.0;
    let recent_pen = recent.iter().filter(|&&x| x == r).count() as f64 * 1.6;
    let total_v: usize = visit_ct.iter().copied().sum::<usize>().max(1);
    let share = visit_ct[r] as f64 / total_v as f64;
    let over_pen = if share > (1.0 / COUNT as f64) * 1.25 {
        (share * COUNT as f64 - 1.25) * 4.5
    } else {
        0.0
    };
    let mut cycle_pen = 0.0;
    let n = recent.len();
    if n >= 2 && recent[n - 1] != r && recent[n - 2] == r {
        cycle_pen += 3.5;
    }
    let phase = ((step as f64) * 0.021 + r as f64 * 1.1).sin() * g.stepw[r];
    let explore = (surprise * 0.5).clamp(0.0, 0.35);

    let gb = goal_bias.get(r).copied().unwrap_or(0.0) * 2.2;
    (g.w[r] + novelty.min(16.0) * 1.3 + phase + explore + gb - recent_pen - over_pen - cycle_pen)
        * hit
        * 0.075
}
struct Episode {
    visits: [usize; COUNT],
    trans: [u32; COUNT * COUNT],
    act_rate: f64,
    cons_rate: f64,
    surprise_rate: f64,
    info_gain: f64,
}
fn simulate(
    seed: u64,
    g: &Genome,
    use_self: bool,
    base_visits: &[u64; COUNT],
    fallback: &mut [f64],
    learn: bool,
) -> Episode {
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
    let mut cons_sum = vec![0.0f64; COUNT * COUNT * PARTS];
    let mut cons_n = vec![0u32; COUNT * COUNT * PARTS];
    let mut a_ok = 0u64;
    let mut a_tot = 0u64;
    let mut c_ok = 0u64;
    let mut c_tot = 0u64;
    let mut surp = 0u64;
    let mut surprise = 0.5f64;
    let mut prev_ent = 0.0f64;
    let mut info_gain = 0.0f64;

    let mx = base_visits.iter().copied().max().unwrap_or(0).max(1) as f64;
    let mut goal_bias = [0.0f64; COUNT];
    for r in 0..COUNT {
        goal_bias[r] = 1.0 - (base_visits[r] as f64 / mx);
    }
    for step in 0..STEPS {
        world.step();
        let seen = world.seen_from(here);
        notes[here.index()] = Some(Note {
            when: world.minute,
            light: seen.light,
            warmth: seen.warmth,
            sound: seen.sound,
        });
        last_visit[here.index()] = step as u64;
        visits[here.index()] += 1;
        if step % 5 == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                if let Some(note) = notes[about.index()] {
                    let age = world.minute - note.when;
                    if age <= HORIZON {
                        lived.push((
                            view(world.minute, seen.daylight, seen.outside, note, about),
                            world.seen_from(about).light,
                        ));
                    }
                }
            }
        }
        if probe.is_none() && lived.len() >= 64 {
            probe = Some(Probe::learn(&probe::thinned(&lived, 4000), NEIGHBOURS));
            lived.clear();
        } else if probe.is_some() && lived.len() >= 32 {
            if let Some(_p) = probe.take() {
                probe = Some(Probe::learn(&probe::thinned(&lived, 4000), NEIGHBOURS));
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

        let fbk = (here.index() * PARTS + pod) * COUNT;
        let mut pred = here.index();
        let mut bv = -1e9f64;
        for r in 0..COUNT {
            if fallback[fbk + r] > bv {
                bv = fallback[fbk + r];
                pred = r;
            }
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
            sc += (asked_when[c][pod] / (asked_count[c] + 1.0)) * 0.1;
            sc -= (regime(world.minute) - (c as f64 / COUNT as f64)).abs() * 0.05;
            if let Some(p) = &probe {
                if let Some(note) = notes[c] {
                    if world.minute - note.when <= HORIZON {
                        sc += p.guess(&view(world.minute, seen.daylight, seen.outside, note, cand))
                            * 0.01;
                    }
                }
            }
            if use_self {
                sc += arbiter_bias(
                    g,
                    cand,
                    step,
                    &last_visit,
                    &visits,
                    &recent,
                    surprise,
                    &goal_bias,
                );
                sc += goal_bias[c] * 2.5;
            }
            if sc > bs {
                bs = sc;
                br = cand;
            }
        }
        if br != here {
            let act_ok = pred == br.index();
            a_tot += 1;
            if act_ok {
                a_ok += 1;
            }
            let ck = here.index() * COUNT * PARTS + br.index() * PARTS + pod;
            let cn = cons_n[ck];
            let pred_good = if cn == 0 {
                true
            } else {
                (cons_sum[ck] / cn as f64) >= 0.0
            };
            let actual_good = asked_when[br.index()][pod] > 1.0;
            c_tot += 1;
            if pred_good == actual_good {
                c_ok += 1;
            }
            cons_sum[ck] += if actual_good { 1.0 } else { -1.0 };
            cons_n[ck] += 1;
            if !act_ok {
                surp += 1;
            }
            surprise = if a_tot > 0 {
                surp as f64 / a_tot as f64
            } else {
                0.5
            };
            if learn {
                for r in 0..COUNT {
                    fallback[fbk + r] *= 0.99;
                }
                fallback[fbk + br.index()] += 1.0;
            }
            trans[here.index() * COUNT + br.index()] += 1;
            if recent.len() >= 14 {
                recent.pop_front();
            }
            recent.push_back(br.index());
            here = br;
        }
        if step > 0 && step % 200 == 0 {
            let tot = step as f64;
            let mut ent = 0.0;
            for &v in &visits {
                if v > 0 {
                    let p = v as f64 / tot;
                    ent -= p * p.ln();
                }
            }
            info_gain += (ent - prev_ent).max(0.0);
            prev_ent = ent;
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
    let sr = if a_tot > 0 {
        surp as f64 / a_tot as f64
    } else {
        1.0
    };
    Episode {
        visits,
        trans,
        act_rate: ar,
        cons_rate: cr,
        surprise_rate: sr,
        info_gain,
    }
}
fn diversity(vis: &[usize; COUNT], tr: &[u32; COUNT * COUNT]) -> (f64, usize, f64) {
    let total: usize = vis.iter().copied().sum::<usize>().max(1);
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
    let top = mx / total as f64;
    let ttot: u32 = tr.iter().copied().sum::<u32>().max(1);
    let mut tent = 0.0;
    let mut tnz = 0usize;
    for &v in tr {
        if v > 0 {
            tnz += 1;
            let p = v as f64 / ttot as f64;
            tent -= p * p.ln();
        }
    }
    let pen = if top > 0.22 {
        (top - 0.22) * 650.0
    } else if nv < 8 {
        (8 - nv) as f64 * 160.0
    } else {
        0.0
    };
    let div = ent / (COUNT as f64).ln().max(1.0) * 26.0
        + (nv as f64) * 10.0
        + tent * 6.0
        + (tnz as f64) * 0.4;
    ((div - pen).max(-200.0), nv, top)
}

fn fitness(ep: &Episode, goal_bias: &[f64; COUNT]) -> (f64, f64, f64) {
    let (dscore, nv, top) = diversity(&ep.visits, &ep.trans);
    let gate = if nv < 5 {
        -180.0 + (nv as f64) * 20.0
    } else if top > 0.45 {
        -120.0 * (top - 0.45) / 0.55
    } else if nv >= 8 && top <= 0.28 {
        18.0
    } else if nv >= 7 && top <= 0.35 {
        8.0
    } else {
        0.0
    };
    let total: usize = ep.visits.iter().copied().sum::<usize>().max(1);
    let mut under = 0.0;
    let mut under_n = 0.0;
    for r in 0..COUNT {
        if ep.visits[r] > 0 {
            under += goal_bias[r] * ep.visits[r] as f64;
            under_n += ep.visits[r] as f64;
        }
    }
    let goal_progress = if under_n > 0.0 { under / under_n } else { 0.0 };
    let competence = ep.act_rate * 45.0 + (1.0 - ep.surprise_rate) * 20.0 + ep.cons_rate * 15.0;
    let curiosity = (ep.info_gain * 3.0).min(8.0);
    let d = (dscore * 0.15).clamp(-20.0, 20.0);
    (
        gate + goal_progress * 40.0 + competence + curiosity + d,
        nv as f64,
        top,
    )
}
#[derive(Clone)]
struct Persist {
    runs: u64,
    genome: Genome,
    visits: [u64; COUNT],
    fallback: Vec<f64>,
    hist: Vec<(u64, f64, f64, f64, f64, f64)>,
}
impl Persist {
    fn new() -> Self {
        Persist {
            runs: 0,
            genome: Genome {
                ops: Vec::new(),
                w: [0.0; COUNT],
                stepw: [0.0; COUNT],
            },
            visits: [0; COUNT],
            fallback: vec![0.0; COUNT * PARTS * COUNT],
            hist: Vec::new(),
        }
    }
    fn load() -> Option<Self> {
        let s = fs::read_to_string(MEM_PATH).ok()?;
        let mut p = Persist::new();
        let mut got = false;
        for line in s.lines() {
            let t: Vec<&str> = line.split_whitespace().collect();
            if t.is_empty() {
                continue;
            }
            match t[0] {
                "runs" => {
                    if let Some(v) = t.get(1).and_then(|x| x.parse().ok()) {
                        p.runs = v;
                        got = true;
                    }
                }
                "ops" => {
                    p.genome.ops = t[1..].iter().filter_map(|x| x.parse().ok()).collect();
                }
                "w" => {
                    for (i, x) in t[1..].iter().enumerate() {
                        if i < COUNT {
                            p.genome.w[i] = x.parse().unwrap_or(0.0);
                        }
                    }
                }
                "stepw" => {
                    for (i, x) in t[1..].iter().enumerate() {
                        if i < COUNT {
                            p.genome.stepw[i] = x.parse().unwrap_or(0.0);
                        }
                    }
                }
                "visits" => {
                    for (i, x) in t[1..].iter().enumerate() {
                        if i < COUNT {
                            p.visits[i] = x.parse().unwrap_or(0);
                        }
                    }
                }
                "fallback" => {
                    for (i, x) in t[1..].iter().enumerate() {
                        if i < p.fallback.len() {
                            p.fallback[i] = x.parse().unwrap_or(0.0);
                        }
                    }
                }
                "hist" => {
                    if t.len() >= 7 {
                        if let (Ok(a), Ok(b), Ok(c), Ok(d), Ok(e), Ok(f)) = (
                            t[1].parse(),
                            t[2].parse(),
                            t[3].parse(),
                            t[4].parse(),
                            t[5].parse(),
                            t[6].parse(),
                        ) {
                            p.hist.push((a, b, c, d, e, f));
                        }
                    }
                }
                _ => {}
            }
        }
        if got {
            Some(p)
        } else {
            None
        }
    }
    fn save(&self) {
        let mut s = String::new();
        s.push_str(&format!("version 1\nruns {}\n", self.runs));
        s.push_str(&format!(
            "ops {}\n",
            self.genome
                .ops
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        ));
        s.push_str(&format!(
            "w {}\n",
            self.genome
                .w
                .iter()
                .map(|x| format!("{:.6}", x))
                .collect::<Vec<_>>()
                .join(" ")
        ));
        s.push_str(&format!(
            "stepw {}\n",
            self.genome
                .stepw
                .iter()
                .map(|x| format!("{:.6}", x))
                .collect::<Vec<_>>()
                .join(" ")
        ));
        s.push_str(&format!(
            "visits {}\n",
            self.visits
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        ));
        s.push_str(&format!(
            "fallback {}\n",
            self.fallback
                .iter()
                .map(|x| format!("{:.4}", x))
                .collect::<Vec<_>>()
                .join(" ")
        ));
        for h in &self.hist {
            s.push_str(&format!(
                "hist {} {:.4} {:.4} {:.4} {:.4} {:.4}\n",
                h.0, h.1, h.2, h.3, h.4, h.5
            ));
        }
        let _ = fs::write(MEM_PATH, s);
    }
}
struct MemLock(std::path::PathBuf);
impl Drop for MemLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn acquire_lock() -> Option<MemLock> {
    let lpath = "../../runs/persistent_memory.lock";
    let _ = fs::create_dir_all(Path::new("../../runs"));
    for _ in 0..240 {
        if let Ok(_) = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(lpath)
        {
            return Some(MemLock(Path::new(lpath).to_path_buf()));
        }

        if let Ok(md) = fs::metadata(lpath) {
            if let Ok(modified) = md.modified() {
                if modified
                    .elapsed()
                    .map(|d| d.as_secs() > 60)
                    .unwrap_or(false)
                {
                    let _ = fs::remove_file(lpath);
                    continue;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    None
}
fn main() {
    let _lock = acquire_lock();
    let args: Vec<String> = std::env::args().collect();
    let reset = args.iter().any(|a| a == "reset");
    let pool = load_crystal_pool();
    let mut mem = if reset {
        Persist::new()
    } else {
        Persist::load().unwrap_or_else(Persist::new)
    };
    if mem.genome.ops.is_empty() {
        mem.genome = g0(&pool);
    }
    let resumed = !reset && mem.runs > 0;
    let runs_this = 3usize;
    let seeds = [1u64, 42, 123];
    let mut out = String::new();
    out.push_str("=== PERSISTENT AGENT (nexus): persistent memory always + long-term goals ===\n");
    out.push_str(&format!(
        "session_start runs_before={} resumed={} crystal_pool={}\n",
        mem.runs,
        resumed,
        pool.len()
    ));
    out.push_str("long_term_goal = competently inhabit the whole house: fill least-visited rooms (accumulated memory) + stable diversity + self-prediction.\n");
    for run in 0..runs_this {
        let run_id = mem.runs;

        let mx = mem.visits.iter().copied().max().unwrap_or(0).max(1) as f64;
        let mut goal_bias = [0.0f64; COUNT];
        for r in 0..COUNT {
            goal_bias[r] = 1.0 - (mem.visits[r] as f64 / mx);
        }

        let mut best = mem.genome.clone();
        let mut bf: f64 = -1e18;
        for &sd in &seeds {
            let mut fb = mem.fallback.clone();
            let ep = simulate(sd, &best, true, &mem.visits, &mut fb, false);
            let (f, _, _) = fitness(&ep, &goal_bias);
            bf = bf.max(f);
        }
        let mut sf_sum = 0.0;
        for &sd in &seeds {
            let mut fb = mem.fallback.clone();
            let ep = simulate(sd, &best, true, &mem.visits, &mut fb, false);
            let (f, _, _) = fitness(&ep, &goal_bias);
            sf_sum += f;
        }
        let mut best_fit = sf_sum / seeds.len() as f64;
        for gen in 0..4usize {
            for i in 0..8usize {
                let c = if run == 0 && gen == 0 && i < 4 {
                    g_rnd(
                        &pool,
                        71000 + run as u64 * 1000 + gen as u64 * 100 + i as u64,
                    )
                } else {
                    g_mut(
                        &best,
                        &pool,
                        72000 + run as u64 * 2000 + gen as u64 * 200 + i as u64 * 17,
                    )
                };
                let mut fsum = 0.0;
                for &sd in &seeds {
                    let mut fb = mem.fallback.clone();
                    let ep = simulate(sd, &c, true, &mem.visits, &mut fb, false);
                    let (f, _, _) = fitness(&ep, &goal_bias);
                    fsum += f;
                }
                let fs = fsum / seeds.len() as f64;
                if fs > best_fit {
                    best_fit = fs;
                    best = c;
                }
            }
        }

        let sd = seeds[(run_id as usize) % seeds.len()];
        let ep = simulate(sd, &best, true, &mem.visits, &mut mem.fallback, true);
        for r in 0..COUNT {
            mem.visits[r] += ep.visits[r] as u64;
        }
        let (dscore, nv, top) = diversity(&ep.visits, &ep.trans);
        mem.runs += 1;
        mem.hist.push((
            run_id,
            nv as f64,
            top,
            ep.act_rate,
            ep.cons_rate,
            ep.surprise_rate,
        ));
        if mem.hist.len() > 30 {
            mem.hist.remove(0);
        }
        mem.genome = best;
        out.push_str(&format!("run {} fit={:.1} rooms={} top={:.0}% action={:.3} cons={:.3} surprise={:.3} div={:.1} visits_total={:?}\n",run_id,best_fit,nv,top*100.0,ep.act_rate,ep.cons_rate,ep.surprise_rate,dscore,mem.visits));
        mem.save();
    }

    let known = mem.visits.iter().filter(|&&v| v > 0).count();
    let coverage = known as f64 / COUNT as f64;
    let recent: Vec<_> = mem.hist.iter().rev().take(5).cloned().collect();
    let balance = if recent.is_empty() {
        0.0
    } else {
        recent.iter().filter(|h| h.2 <= 0.28).count() as f64 / recent.len() as f64
    };
    let comp = if recent.is_empty() {
        0.0
    } else {
        let a: f64 = recent.iter().map(|h| h.3).sum::<f64>() / recent.len() as f64;
        (a / 0.7).min(1.0)
    };
    let overall = (coverage + balance + comp) / 3.0;
    out.push_str(&format!(
        "GOAL coverage={:.2} ({} /{} rooms) balance={:.2} competence={:.2} overall={:.2}\n",
        coverage, known, COUNT, balance, comp, overall
    ));
    out.push_str(&format!(
        "MEMORY persisted: runs={} rooms_known={} file={}\n",
        mem.runs, known, MEM_PATH
    ));
    out.push_str("NOTE: real persistent memory (genome, self-model, accumulated visits, history) across invocations; long-term goal = cover least-visited rooms with diversity+competence. nexus glue, loom/trace untouched. no consciousness.\n");
    let _ = fs::create_dir_all(Path::new("../../runs"));
    let _ = fs::write(Path::new("../../runs/persistent_agent.txt"), &out);
    print!("{}", out);
}
