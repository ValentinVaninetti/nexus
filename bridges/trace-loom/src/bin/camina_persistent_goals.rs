use std::collections::VecDeque;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;

const NEIGHBOURS: usize = 8;
const HORIZON: u64 = 500;
const PARTS: usize = 6;
const STEPS: usize = 900;
const CONS_LEN: usize = COUNT * COUNT * PARTS;
const DEF_MEM: &str = "../../runs/persistent_goals_memory.txt";
const FROZEN_MEM: &str = "../../runs/persistent_goals_memory_fbonly25_frozencons_a02_q4ps10_1221.txt";
const DEF_OUT: &str = "../../runs/persistent_goals.txt";

fn profile_frozen() -> bool {
    match env::var("NEXUS_PROFILE") {
        Ok(v) => !(v.eq_ignore_ascii_case("canonical") || v.eq_ignore_ascii_case("canon") || v.eq_ignore_ascii_case("baseline")),
        Err(_) => true,
    }
}

fn default_mem() -> &'static str {
    if profile_frozen() { FROZEN_MEM } else { DEF_MEM }
}

fn env_f64(name: &str) -> Option<f64> {
    env::var(name).ok().and_then(|v| v.parse().ok())
}

fn env_u64(name: &str) -> Option<u64> {
    env::var(name).ok().and_then(|v| v.parse().ok())
}

fn env_usize(name: &str) -> Option<usize> {
    env::var(name).ok().and_then(|v| v.parse().ok())
}

fn env_flag(name: &str) -> Option<bool> {
    env::var(name).ok().map(|v| matches!(v.as_str(), "1" | "true" | "yes"))
}

struct Config {
    mem_path: String,
    out_path: String,
    reset: bool,
    consolidate_only: bool,
    predict: bool,
    base_rate: f64,
    freeze_until: u64,
    use_curr: bool,
    freeze_genome: bool,
    freeze_visits: bool,
    pool: Vec<usize>,
    pred_scale: f64,
    cons_alpha: f64,
    e2: bool,
    query_every: usize,
    obs_w: f64,
    obs_tau: f64,
    probe_w: f64,
    trace_scale: f64,
    shift: bool,
    ext_offer: Option<(usize, f64)>,
    ext_cap: f64,
}

impl Config {
    fn from_env(args: &[String]) -> Self {
        let frozen = profile_frozen();
        let freeze_fallback = env_flag("NEXUS_FREEZE_FALLBACK").unwrap_or(frozen);
        let base_rate = env_f64("NEXUS_FB_RATE").unwrap_or(if freeze_fallback { 0.0 } else { 1.0 }).clamp(0.0, 1.0);
        let ext_offer = match (env_usize("NEXUS_EXT_ROOM"), env_f64("NEXUS_EXT_VALUE").unwrap_or(0.0)) {
            (Some(room), value) if value > 0.0 && room < COUNT => Some((room, value)),
            _ => None,
        };
        let e2 = match env::var("NEXUS_E2") {
            Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("no")),
            Err(_) => true,
        };
        let shift = matches!(env::var("NEXUS_SHIFT").ok().as_deref(), Some("1") | Some("true") | Some("yes"));
        Self {
            mem_path: env::var("NEXUS_MEM_PATH").unwrap_or_else(|_| default_mem().to_string()),
            out_path: env::var("NEXUS_OUT").unwrap_or_else(|_| DEF_OUT.to_string()),
            reset: args.iter().any(|a| a == "reset"),
            consolidate_only: args.iter().any(|a| a == "consolidate"),
            predict: env::var("NEXUS_NO_PREDICT").is_err(),
            base_rate,
            freeze_until: env_u64("NEXUS_FB_FREEZE_UNTIL").unwrap_or(0),
            use_curr: env::var("NEXUS_NO_CURRICULUM").is_err(),
            freeze_genome: env_flag("NEXUS_FREEZE_GENOME").unwrap_or(false),
            freeze_visits: env_flag("NEXUS_FREEZE_VISITS").unwrap_or(false),
            pool: load_crystal_pool(),
            pred_scale: env_f64("NEXUS_PRED_SCALE").unwrap_or(if frozen { 15.0 } else { 2.0 }),
            cons_alpha: env_f64("NEXUS_CONS_ALPHA").unwrap_or(if frozen { 0.02 } else { 0.05 }).clamp(0.0, 1.0),
            e2,
            query_every: env_usize("NEXUS_QUERY_EVERY").unwrap_or(if frozen { 4 } else { 5 }).max(1),
            obs_w: env_f64("NEXUS_OBS_W").unwrap_or(50.0),
            obs_tau: env_f64("NEXUS_OBS_TAU").unwrap_or(if frozen { 480.0 } else { 120.0 }).clamp(1.0, 10000.0),
            probe_w: env_f64("NEXUS_PROBE_W").unwrap_or(0.01),
            trace_scale: env_f64("NEXUS_TRACE_SCALE").unwrap_or(1.0).clamp(0.0, 2.0),
            shift,
            ext_offer,
            ext_cap: env_f64("NEXUS_EXT_CAP").unwrap_or(6.0),
        }
    }
}

#[derive(Clone, Copy)]
struct Runtime { fb_rate: f64, day_g: f64 }

#[derive(Clone, Copy)]
struct Note { when: u64, light: f64, warmth: f64, sound: f64, daylight: f64 }

fn part_of_day(minute: u64) -> usize {
    ((minute / 240) % PARTS as u64) as usize
}

fn asked_about(_minute: u64, key: u64) -> Room {
    ROOMS[key as usize % ROOMS.len()]
}

fn view(minute: u64, daylight: f64, outside: f64, note: Note, here: Room) -> Vec<f64> {
    vec![daylight, outside, note.light, note.warmth, note.sound, (minute - note.when) as f64, here.index() as f64]
}

fn regime(minute: u64) -> f64 {
    ((minute / 240) % PARTS as u64) as f64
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
struct Genome { ops: Vec<usize>, w: [f64; COUNT], stepw: [f64; COUNT] }

fn g0(pool: &[usize]) -> Genome {
    let mut ops = Vec::new();
    for i in (0..pool.len()).step_by(9.max(pool.len() / 10).max(1)).take(10) {
        ops.push(pool[i]);
    }
    Genome { ops, w: [0.0; COUNT], stepw: [0.0; COUNT] }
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
            g.ops[i] = pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()];
        } else {
            g.ops.remove(i);
        }
    }
    if rnd(&mut x) > 0.3 && g.ops.len() < 16 {
        g.ops.push(pool[((rnd(&mut x) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len()]);
    }
    for i in 0..COUNT {
        g.w[i] = (g.w[i] + rnd(&mut x) * 1.4).clamp(-12.0, 12.0);
        g.stepw[i] = (g.stepw[i] + rnd(&mut x) * 0.9).clamp(-5.0, 5.0);
    }
    g
}

#[derive(Clone, Copy)]
struct Policy { goal_w: f64, pred_w: f64, arb_w: f64, div_mult: f64 }

fn policy_for(stage: u64, use_curr: bool) -> Policy {
    let s = if use_curr { stage.min(4) } else { 0 } as f64;
    Policy {
        goal_w: (2.5 - 0.45 * s).max(0.8),
        pred_w: 0.9 + 0.55 * s,
        arb_w: 1.0 + 0.18 * s,
        div_mult: (1.0 - 0.16 * s).max(0.35),
    }
}

fn apply_shift(w: &mut World) {
    w.restless = 0.95;
    w.lights_it = 0.95;
    for r in 0..COUNT {
        w.sources[r] = (0.55f64 - w.sources[r]).max(0.0);
        w.lamps[r] = !w.lamps[r];
        w.heaters[r] = !w.heaters[r];
    }
}

fn commit_of(best_comp: f64) -> f64 {
    best_comp.clamp(0.0, 0.92)
}

fn arbiter_bias(g: &Genome, room: Room, step: usize, last_visit: &[u64; COUNT], visit_ct: &[usize; COUNT], recent: &VecDeque<usize>, surprise: f64) -> f64 {
    if g.ops.is_empty() {
        return 0.0;
    }
    let nc = g.ops.len().max(1);
    let mut hit = 0.0;
    for &op in &g.ops {
        let sig = (step as u64).wrapping_add((room.index() as u64).wrapping_mul(1315423911)).wrapping_add((op as u64).wrapping_mul(1000000009));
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
    let over_pen = if share > (1.0 / COUNT as f64) * 1.25 { (share * COUNT as f64 - 1.25) * 4.5 } else { 0.0 };
    let mut cycle_pen = 0.0;
    let n = recent.len();
    if n >= 2 && recent[n - 1] != r && recent[n - 2] == r {
        cycle_pen += 3.5;
    }
    let phase = ((step as f64) * 0.021 + r as f64 * 1.1).sin() * g.stepw[r];
    let explore = (surprise * 0.5).clamp(0.0, 0.35);
    (g.w[r] + novelty.min(16.0) * 1.3 + phase + explore - recent_pen - over_pen - cycle_pen) * hit * 0.075
}

struct Episode {
    visits: [usize; COUNT],
    trans: [u32; COUNT * COUNT],
    act_rate: f64,
    cons_rate: f64,
    surprise_rate: f64,
    info_gain: f64,
    m_top: usize,
    m_tot: usize,
    comp_pre: f64,
    comp_late: f64,
    day_xx: f64,
    day_xy: f64,
}

fn simulate(cfg: &Config, rt: &Runtime, seed: u64, g: &Genome, use_self: bool, base_visits: &[u64; COUNT], fallback: &mut [f64], cons: &mut [f64], learn: bool, predict: bool, pol: &Policy, commit: f64) -> Episode {
    let mut world = World::new(seed);
    world.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut obs: [Option<Note>; COUNT] = [None; COUNT];
    let mut asked_count = [1.0f64; COUNT];
    let mut asked_when = [[1.0f64; PARTS]; COUNT];
    let mut last_visit = [0u64; COUNT];
    let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut probe: Option<Probe> = None;
    let mut visits = [0usize; COUNT];
    let mut recent: VecDeque<usize> = VecDeque::with_capacity(16);
    let mut trans = [0u32; COUNT * COUNT];
    let mut a_ok = 0u64;
    let mut a_tot = 0u64;
    let mut c_ok = 0u64;
    let mut c_tot = 0u64;
    let mut surp = 0u64;
    let mut m_top = 0usize;
    let mut m_tot = 0usize;
    let mut d_xx = 0.0f64;
    let mut d_xy = 0.0f64;
    let mut p_a = 0u64;
    let mut p_t = 0u64;
    let mut p_c = 0u64;
    let mut p_d = 0u64;
    let mut l_a = 0u64;
    let mut l_t = 0u64;
    let mut l_c = 0u64;
    let mut l_d = 0u64;
    let mut surprise = 0.5f64;
    let mut prev_ent = 0.0f64;
    let mut info_gain = 0.0f64;
    let mx = base_visits.iter().copied().max().unwrap_or(0).max(1) as f64;
    let mut goal_bias = [0.0f64; COUNT];
    for r in 0..COUNT {
        goal_bias[r] = 1.0 - (base_visits[r] as f64 / mx);
    }
    for step in 0..STEPS {
        if step == STEPS / 2 && cfg.shift {
            apply_shift(&mut world);
        }
        world.step();
        let seen = world.seen_from(here);
        if cfg.e2 {
            if let Some(prev) = notes[here.index()] {
                let dd = seen.daylight - prev.daylight;
                if dd.abs() > 1e-6 {
                    let dl = seen.light - prev.light;
                    d_xx += dd * dd;
                    d_xy += dl * dd;
                }
            }
        }
        notes[here.index()] = Some(Note { when: world.minute, light: seen.light, warmth: seen.warmth, sound: seen.sound, daylight: seen.daylight });
        obs[here.index()] = notes[here.index()];
        last_visit[here.index()] = step as u64;
        visits[here.index()] += 1;
        if step % cfg.query_every == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                let sa = world.seen_from(about);
                obs[about.index()] = Some(Note { when: world.minute, light: sa.light, warmth: sa.warmth, sound: sa.sound, daylight: sa.daylight });
                if let Some(note) = notes[about.index()] {
                    let age = world.minute - note.when;
                    if age <= HORIZON {
                        lived.push((view(world.minute, seen.daylight, seen.outside, note, about), sa.light));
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
        let mut sc_arr = [0.0f64; COUNT];
        let mut own_best = -1e18;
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
                        sc += p.guess(&view(world.minute, seen.daylight, seen.outside, note, cand)) * cfg.probe_w;
                    }
                }
            }
            if let Some(o) = obs[c] {
                let age = world.minute - o.when;
                if age <= HORIZON {
                    let lh = if cfg.e2 { (o.light + rt.day_g * (seen.daylight - o.daylight)).clamp(0.0, 1.0) } else { o.light };
                    sc += lh * cfg.obs_w / (1.0 + age as f64 / cfg.obs_tau);
                }
            }
            if use_self {
                sc += arbiter_bias(g, cand, step, &last_visit, &visits, &recent, surprise) * pol.arb_w * cfg.trace_scale;
                sc += goal_bias[c] * pol.goal_w;
            }
            if use_self && predict {
                let ck = here.index() * COUNT * PARTS + c * PARTS + pod;
                sc += cons[ck] * pol.pred_w * cfg.pred_scale;
            }
            sc_arr[c] = sc;
            if sc > own_best {
                own_best = sc;
            }
        }
        if let Some((t, v)) = cfg.ext_offer {
            let ext_eff = v.min(cfg.ext_cap) * (1.0 - commit);
            if ext_eff - own_best > 0.25 {
                sc_arr[t] += ext_eff;
            }
        }
        for &cand in ROOMS.iter() {
            if cand == here {
                continue;
            }
            let sc = sc_arr[cand.index()];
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
            {
                let mut bestp = f64::NEG_INFINITY;
                for &cand in ROOMS.iter() {
                    if cand == here {
                        continue;
                    }
                    let cp = cons[here.index() * COUNT * PARTS + cand.index() * PARTS + pod];
                    if cp > bestp {
                        bestp = cp;
                    }
                }
                m_tot += 1;
                if cons[ck] >= bestp - 1e-9 {
                    m_top += 1;
                }
            }
            let seen_br = world.seen_from(br);
            let actual_good = seen_br.light > seen.light;
            let pred_good = cons[ck] > seen.light;
            c_tot += 1;
            if pred_good == actual_good {
                c_ok += 1;
            }
            let qfirst = step < STEPS / 4;
            let qlate = step >= STEPS * 3 / 4;
            if qfirst {
                p_t += 1;
                if act_ok {
                    p_a += 1;
                }
                p_d += 1;
                if pred_good == actual_good {
                    p_c += 1;
                }
            }
            if qlate {
                l_t += 1;
                if act_ok {
                    l_a += 1;
                }
                l_d += 1;
                if pred_good == actual_good {
                    l_c += 1;
                }
            }
            if !act_ok {
                surp += 1;
            }
            surprise = if a_tot > 0 { surp as f64 / a_tot as f64 } else { 0.5 };
            let fr = rt.fb_rate;
            if learn {
                if fr > 0.0 {
                    for r in 0..COUNT {
                        fallback[fbk + r] *= 1.0 - 0.01 * fr;
                    }
                    fallback[fbk + br.index()] += fr;
                }
                if predict {
                    let a = cfg.cons_alpha;
                    cons[ck] = (1.0 - a) * cons[ck] + a * seen_br.light;
                }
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
    let ar = if a_tot > 0 { a_ok as f64 / a_tot as f64 } else { 0.0 };
    let cr = if c_tot > 0 { c_ok as f64 / c_tot as f64 } else { 0.0 };
    let sr = if a_tot > 0 { surp as f64 / a_tot as f64 } else { 1.0 };
    let cpf = if p_t > 0 { p_a as f64 / p_t as f64 } else { 0.0 };
    let ccf = if p_d > 0 { p_c as f64 / p_d as f64 } else { 0.0 };
    let cpl = if l_t > 0 { l_a as f64 / l_t as f64 } else { 0.0 };
    let ccl = if l_d > 0 { l_c as f64 / l_d as f64 } else { 0.0 };
    Episode { visits, trans, act_rate: ar, cons_rate: cr, surprise_rate: sr, info_gain, m_top, m_tot, comp_pre: 0.7 * cpf + 0.3 * ccf, comp_late: 0.7 * cpl + 0.3 * ccl, day_xx: d_xx, day_xy: d_xy }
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
    let pen = if top > 0.22 { (top - 0.22) * 650.0 } else if nv < 8 { (8 - nv) as f64 * 160.0 } else { 0.0 };
    let div = ent / (COUNT as f64).ln().max(1.0) * 26.0 + (nv as f64) * 10.0 + tent * 6.0 + (tnz as f64) * 0.4;
    ((div - pen).max(-200.0), nv, top)
}

#[derive(Clone)]
struct Goal { id: u64, metric: String, target: f64 }

#[derive(Clone, Copy)]
struct Metrics { coverage: f64, balance: f64, competence: f64, surprise: f64 }

fn metrics(visits: &[u64; COUNT], hist: &[(u64, f64, f64, f64, f64, f64)]) -> Metrics {
    let known = visits.iter().filter(|&&v| v > 0).count();
    let coverage = known as f64 / COUNT as f64;
    let rec: Vec<_> = hist.iter().rev().take(5).cloned().collect();
    let balance = if rec.is_empty() { 0.0 } else { rec.iter().filter(|h| h.2 <= 0.28).count() as f64 / rec.len() as f64 };
    let competence = if rec.is_empty() { 0.0 } else { let a: f64 = rec.iter().map(|h| h.3).sum::<f64>() / rec.len() as f64; let c: f64 = rec.iter().map(|h| h.4).sum::<f64>() / rec.len() as f64; 0.7 * a + 0.3 * c };
    let surprise = if rec.is_empty() { 1.0 } else { rec.iter().map(|h| h.5).sum::<f64>() / rec.len() as f64 };
    Metrics { coverage, balance, competence, surprise }
}

fn progress(g: &Goal, m: &Metrics) -> f64 {
    match g.metric.as_str() {
        "coverage" => m.coverage,
        "competence" => m.competence,
        "low_surprise" => 1.0 - m.surprise,
        "balance" => m.balance,
        _ => 0.0,
    }
}

fn reached(g: &Goal, m: &Metrics) -> bool {
    progress(g, m) >= g.target - 1e-9
}

fn next_goal(m: &Metrics, prev_id: u64) -> Goal {
    let id = prev_id + 1;
    if m.coverage < 1.0 {
        return Goal { id, metric: "coverage".into(), target: 1.0 };
    }
    if m.competence < 0.75 {
        return Goal { id, metric: "competence".into(), target: 0.75 };
    }
    if 1.0 - m.surprise < 0.65 {
        return Goal { id, metric: "low_surprise".into(), target: 0.65 };
    }
    if m.balance < 1.0 {
        return Goal { id, metric: "balance".into(), target: 1.0 };
    }
    let t = (m.competence + 0.05).min(0.92);
    Goal { id, metric: "competence".into(), target: t }
}

fn fitness(ep: &Episode, goal_bias: &[f64; COUNT], goal: &Goal, pol: &Policy) -> (f64, f64, f64) {
    let (dscore, nv, top) = diversity(&ep.visits, &ep.trans);
    let gate = if nv < 5 { -180.0 + (nv as f64) * 20.0 } else if top > 0.45 { -120.0 * (top - 0.45) / 0.55 } else if nv >= 8 && top <= 0.28 { 18.0 } else if nv >= 7 && top <= 0.35 { 8.0 } else { 0.0 };
    let mut under = 0.0;
    let mut under_n = 0.0;
    for r in 0..COUNT {
        if ep.visits[r] > 0 {
            under += goal_bias[r] * ep.visits[r] as f64;
            under_n += ep.visits[r] as f64;
        }
    }
    let gp = if under_n > 0.0 { under / under_n } else { 0.0 };
    let goal_term = match goal.metric.as_str() {
        "coverage" => gp * 55.0,
        "competence" => ep.act_rate * 50.0 + ep.cons_rate * 25.0,
        "low_surprise" => (1.0 - ep.surprise_rate) * 55.0,
        "balance" => if top <= 0.28 { 25.0 } else { 25.0 * (0.45 - top).max(0.0) / 0.17 },
        _ => gp * 45.0,
    };
    let base = (1.0 - ep.surprise_rate) * 12.0 + ep.act_rate * 10.0 + ep.cons_rate * 8.0;
    let curiosity = (ep.info_gain * 3.0).min(8.0);
    let d = (dscore * 0.12 * pol.div_mult).clamp(-16.0, 16.0);
    let consistency = if ep.m_tot > 0 { ep.m_top as f64 / ep.m_tot as f64 } else { 0.0 };
    let cov_soft = nv as f64 / COUNT as f64;
    (gate * pol.div_mult + goal_term + base + curiosity + d + consistency * 12.0 + cov_soft * 6.0, nv as f64, top)
}

#[derive(Clone)]
struct Persist {
    runs: u64,
    stage: u64,
    comp_runs: u64,
    best_comp: f64,
    resist: f64,
    agg_n: u64,
    agg_act: f64,
    agg_cons: f64,
    agg_surp: f64,
    agg_top: f64,
    genome: Genome,
    visits: [u64; COUNT],
    fallback: Vec<f64>,
    cons: Vec<f64>,
    goals: Vec<Goal>,
    active: usize,
    hist: Vec<(u64, f64, f64, f64, f64, f64)>,
    ghist: Vec<(u64, u64)>,
    day_g: f64,
    day_xx: f64,
    day_xy: f64,
}

impl Persist {
    fn new() -> Self {
        Self {
            runs: 0,
            stage: 0,
            comp_runs: 0,
            best_comp: 0.0,
            resist: 0.0,
            agg_n: 0,
            agg_act: 0.0,
            agg_cons: 0.0,
            agg_surp: 0.0,
            agg_top: 0.0,
            genome: Genome { ops: Vec::new(), w: [0.0; COUNT], stepw: [0.0; COUNT] },
            visits: [0; COUNT],
            fallback: vec![0.0; COUNT * PARTS * COUNT],
            cons: vec![0.0; CONS_LEN],
            goals: vec![Goal { id: 0, metric: "coverage".into(), target: 1.0 }],
            active: 0,
            hist: Vec::new(),
            ghist: Vec::new(),
            day_g: 0.0,
            day_xx: 0.0,
            day_xy: 0.0,
        }
    }

    fn load(path: &str) -> Option<Self> {
        let s = fs::read_to_string(path).ok()?;
        let mut p = Persist::new();
        p.goals.clear();
        let mut got = false;
        for line in s.lines() {
            let t: Vec<&str> = line.split_whitespace().collect();
            if t.is_empty() {
                continue;
            }
            match t[0] {
                "runs" => { if let Some(v) = t.get(1).and_then(|x| x.parse().ok()) { p.runs = v; got = true; } }
                "stage" => { if let Some(v) = t.get(1).and_then(|x| x.parse().ok()) { p.stage = v; } }
                "best_comp" => { if let Some(v) = t.get(1).and_then(|x| x.parse().ok()) { p.best_comp = v; } }
                "resist" => { if let Some(v) = t.get(1).and_then(|x| x.parse().ok()) { p.resist = v; } }
                "comp_runs" => { if let Some(v) = t.get(1).and_then(|x| x.parse().ok()) { p.comp_runs = v; } }
                "agg" => { if t.len() >= 6 { p.agg_n = t[1].parse().unwrap_or(0); p.agg_act = t[2].parse().unwrap_or(0.0); p.agg_cons = t[3].parse().unwrap_or(0.0); p.agg_surp = t[4].parse().unwrap_or(0.0); p.agg_top = t[5].parse().unwrap_or(0.0); } }
                "ops" => { p.genome.ops = t[1..].iter().filter_map(|x| x.parse().ok()).collect(); }
                "w" => { for (i, x) in t[1..].iter().enumerate() { if i < COUNT { p.genome.w[i] = x.parse().unwrap_or(0.0); } } }
                "stepw" => { for (i, x) in t[1..].iter().enumerate() { if i < COUNT { p.genome.stepw[i] = x.parse().unwrap_or(0.0); } } }
                "visits" => { for (i, x) in t[1..].iter().enumerate() { if i < COUNT { p.visits[i] = x.parse().unwrap_or(0); } } }
                "fallback" => { for (i, x) in t[1..].iter().enumerate() { if i < p.fallback.len() { p.fallback[i] = x.parse().unwrap_or(0.0); } } }
                "fallback_sparse" => { for tok in &t[1..] { if let Some((i, v)) = tok.split_once(':') { if let (Ok(i), Ok(v)) = (i.parse::<usize>(), v.parse::<f64>()) { if i < p.fallback.len() { p.fallback[i] = v; } } } } }
                "cons" => { for (i, x) in t[1..].iter().enumerate() { if i < p.cons.len() { p.cons[i] = x.parse().unwrap_or(0.0); } } }
                "cons_sparse" => { for tok in &t[1..] { if let Some((i, v)) = tok.split_once(':') { if let (Ok(i), Ok(v)) = (i.parse::<usize>(), v.parse::<f64>()) { if i < p.cons.len() { p.cons[i] = v; } } } } }
                "active" => { if let Some(v) = t.get(1).and_then(|x| x.parse().ok()) { p.active = v; } }
                "goal" => { if t.len() >= 4 { if let (Ok(id), Ok(target)) = (t[1].parse(), t[3].parse()) { p.goals.push(Goal { id, metric: t[2].to_string(), target }); } } }
                "daygain" => { if t.len() >= 4 { p.day_g = t[1].parse().unwrap_or(0.0); p.day_xx = t[2].parse().unwrap_or(0.0); p.day_xy = t[3].parse().unwrap_or(0.0); } }
                "ghist" => { if t.len() >= 3 { if let (Ok(a), Ok(b)) = (t[1].parse(), t[2].parse()) { p.ghist.push((a, b)); } } }
                "hist" => { if t.len() >= 7 { if let (Ok(a), Ok(b), Ok(c), Ok(d), Ok(e), Ok(f)) = (t[1].parse(), t[2].parse(), t[3].parse(), t[4].parse(), t[5].parse(), t[6].parse()) { p.hist.push((a, b, c, d, e, f)); } } }
                _ => {}
            }
        }
        if p.goals.is_empty() {
            p.goals.push(Goal { id: 0, metric: "coverage".into(), target: 1.0 });
            p.active = 0;
        }
        if p.active >= p.goals.len() {
            p.active = p.goals.len() - 1;
        }
        if got { Some(p) } else { None }
    }

    fn serialize(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("version 1\nruns {}\nstage {}\ncomp_runs {}\nbest_comp {:.4}\nresist {:.4}\nagg {} {:.4} {:.4} {:.4} {:.4}\n", self.runs, self.stage, self.comp_runs, self.best_comp, self.resist, self.agg_n, self.agg_act, self.agg_cons, self.agg_surp, self.agg_top));
        s.push_str(&format!("ops {}\n", self.genome.ops.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")));
        s.push_str(&format!("w {}\n", self.genome.w.iter().map(|x| format!("{:.6}", x)).collect::<Vec<_>>().join(" ")));
        s.push_str(&format!("stepw {}\n", self.genome.stepw.iter().map(|x| format!("{:.6}", x)).collect::<Vec<_>>().join(" ")));
        s.push_str(&format!("visits {}\n", self.visits.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")));
        s.push_str(&sparse("fallback", &self.fallback));
        s.push_str(&sparse("cons", &self.cons));
        s.push_str(&format!("active {}\n", self.active));
        for g in &self.goals {
            s.push_str(&format!("goal {} {} {:.4}\n", g.id, g.metric, g.target));
        }
        for h in &self.hist {
            s.push_str(&format!("hist {} {:.4} {:.4} {:.4} {:.4} {:.4}\n", h.0, h.1, h.2, h.3, h.4, h.5));
        }
        for g in &self.ghist {
            s.push_str(&format!("ghist {} {}\n", g.0, g.1));
        }
        s.push_str(&format!("daygain {:.6} {:.6} {:.6}\n", self.day_g, self.day_xx, self.day_xy));
        s
    }

    fn save(&self, path: &str) {
        let _ = fs::write(path, self.serialize());
    }

    fn consolidate(&mut self) -> (usize, usize, usize, usize) {
        let before = self.serialize().len();
        let nz_before = self.fallback.iter().filter(|x| **x != 0.0).count() + self.cons.iter().filter(|x| **x != 0.0).count();
        for v in self.fallback.iter_mut() {
            if v.abs() < 0.05 { *v = 0.0; } else { *v = ((*v) * 10.0).round() / 10.0; }
        }
        for v in self.cons.iter_mut() {
            if v.abs() < 0.01 { *v = 0.0; } else { *v = ((*v) * 1000.0).round() / 1000.0; }
        }
        if self.hist.len() > 10 {
            let d = self.hist.len() - 10;
            self.hist.drain(0..d);
        }
        let after = self.serialize().len();
        let nz_after = self.fallback.iter().filter(|x| **x != 0.0).count() + self.cons.iter().filter(|x| **x != 0.0).count();
        (before, after, nz_before, nz_after)
    }
}

fn sparse(name: &str, v: &[f64]) -> String {
    let prec = if name == "fallback" { 1 } else { 3 };
    let mut s = String::from(name);
    s.push_str("_sparse");
    for (i, x) in v.iter().enumerate() {
        if *x != 0.0 {
            s.push_str(&format!(" {}:{:.prec$}", i, x, prec = prec));
        }
    }
    s.push('\n');
    s
}

struct MemLock(PathBuf);

impl Drop for MemLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn acquire_lock(lpath: &str) -> Option<MemLock> {
    if let Some(parent) = Path::new(lpath).parent() {
        let _ = fs::create_dir_all(parent);
    }
    for _ in 0..240 {
        if let Ok(_) = fs::OpenOptions::new().write(true).create_new(true).open(lpath) {
            return Some(MemLock(Path::new(lpath).to_path_buf()));
        }
        if let Ok(md) = fs::metadata(lpath) {
            if let Ok(modified) = md.modified() {
                if modified.elapsed().map(|d| d.as_secs() > 60).unwrap_or(false) {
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
    let args: Vec<String> = env::args().collect();
    let cfg = Config::from_env(&args);
    let _lock = acquire_lock(&format!("{}.lock", cfg.mem_path));
    let mut mem = if cfg.reset { Persist::new() } else { Persist::load(&cfg.mem_path).unwrap_or_else(Persist::new) };
    let mut rt = Runtime { fb_rate: cfg.base_rate, day_g: mem.day_g };
    if mem.genome.ops.is_empty() {
        mem.genome = g0(&cfg.pool);
    }
    if cfg.consolidate_only {
        let (b, a, nb, na) = mem.consolidate();
        mem.save(&cfg.mem_path);
        println!("CONSOLIDATE bytes {} -> {} ({}%, nonzero {} -> {}) file={}", b, a, if b > 0 { 100 - (a * 100 / b) } else { 0 }, nb, na, cfg.mem_path);
        return;
    }
    let resumed = !cfg.reset && mem.runs > 0;
    let runs_this = 3usize;
    let mut out = String::new();
    out.push_str("=== PERSISTENT GOALS (nexus): memoria SIEMPRE + metas auto-revisadas + predecir-para-actuar + curriculo/consolidacion ===\n");
    out.push_str(&format!("session_start runs_before={} resumed={} stage={} predict_to_act={} curriculum={} crystal_pool={} mem={}\n", mem.runs, resumed, mem.stage, cfg.predict, cfg.use_curr, cfg.pool.len(), cfg.mem_path));
    let mut last_pre = 0.0f64;
    let mut last_late = 0.0f64;
    for run in 0..runs_this {
        let run_id = mem.runs;
        rt.fb_rate = if run_id < cfg.freeze_until { 0.0 } else { cfg.base_rate };
        let base = 10_000u64 + run_id * 3;
        let seeds = [base, base + 1, base + 2];
        let goal = mem.goals[mem.active].clone();
        let pol = policy_for(mem.stage, cfg.use_curr);
        let commit = commit_of(mem.best_comp);
        mem.resist = commit;
        let mx = mem.visits.iter().copied().max().unwrap_or(0).max(1) as f64;
        let mut goal_bias = [0.0f64; COUNT];
        for r in 0..COUNT {
            goal_bias[r] = 1.0 - (mem.visits[r] as f64 / mx);
        }
        let mut best = mem.genome.clone();
        let mut best_fit: f64 = {
            let mut s = 0.0;
            for &sd in &seeds {
                let mut fb = mem.fallback.clone();
                let mut cc = mem.cons.clone();
                let ep = simulate(&cfg, &rt, sd, &best, true, &mem.visits, &mut fb, &mut cc, false, cfg.predict, &pol, commit);
                let (f, _, _) = fitness(&ep, &goal_bias, &goal, &pol);
                s += f;
            }
            s / seeds.len() as f64
        };
        for gen in 0..4usize {
            for i in 0..8usize {
                let c = if run == 0 && gen == 0 && i < 4 {
                    g_rnd(&cfg.pool, 81000 + run as u64 * 1000 + gen as u64 * 100 + i as u64)
                } else {
                    g_mut(&best, &cfg.pool, 82000 + run as u64 * 2000 + gen as u64 * 200 + i as u64 * 17)
                };
                let mut fsum = 0.0;
                for &sd in &seeds {
                    let mut fb = mem.fallback.clone();
                    let mut cc = mem.cons.clone();
                    let ep = simulate(&cfg, &rt, sd, &c, true, &mem.visits, &mut fb, &mut cc, false, cfg.predict, &pol, commit);
                    let (f, _, _) = fitness(&ep, &goal_bias, &goal, &pol);
                    fsum += f;
                }
                let fs = fsum / seeds.len() as f64;
                if fs > best_fit {
                    best_fit = fs;
                    best = c;
                }
            }
        }
        let sd = seeds[run % seeds.len()];
        let ep = simulate(&cfg, &rt, sd, &best, true, &mem.visits, &mut mem.fallback, &mut mem.cons, true, cfg.predict, &pol, commit);
        last_pre = ep.comp_pre;
        last_late = ep.comp_late;
        if cfg.e2 {
            mem.day_xx += ep.day_xx;
            mem.day_xy += ep.day_xy;
            if mem.day_xx > 1e-6 {
                mem.day_g = (mem.day_xy / mem.day_xx).clamp(-2.0, 2.0);
            }
            rt.day_g = mem.day_g;
        }
        if !cfg.freeze_visits {
            for r in 0..COUNT {
                mem.visits[r] += ep.visits[r] as u64;
            }
        }
        let (dscore, nv, top) = diversity(&ep.visits, &ep.trans);
        mem.runs += 1;
        mem.agg_n += 1;
        mem.agg_act += ep.act_rate;
        mem.agg_cons += ep.cons_rate;
        mem.agg_surp += ep.surprise_rate;
        mem.agg_top += top;
        mem.hist.push((run_id, nv as f64, top, ep.act_rate, ep.cons_rate, ep.surprise_rate));
        if mem.hist.len() > 30 {
            mem.hist.remove(0);
        }
        mem.ghist.push((run_id, mem.goals.get(mem.active).map(|g| g.id).unwrap_or(0)));
        if mem.ghist.len() > 30 {
            mem.ghist.remove(0);
        }
        if !cfg.freeze_genome {
            mem.genome = best;
        }
        let m = metrics(&mem.visits, &mem.hist);
        let mut revised = String::new();
        let mut newly_comp = false;
        if reached(&goal, &m) {
            let ng = next_goal(&m, goal.id);
            revised = format!("REVISE goal {} {} {:.2} -> {} {} {:.2}", goal.id, goal.metric, goal.target, ng.id, ng.metric, ng.target);
            if ng.metric == "competence" {
                newly_comp = true;
            }
            mem.goals.push(ng);
            mem.active = mem.goals.len() - 1;
        }
        let mut curr_evt = String::new();
        let active_metric = mem.goals[mem.active].metric.clone();
        if active_metric == "competence" {
            if newly_comp {
                mem.best_comp = m.competence;
                mem.comp_runs = 0;
            }
            mem.comp_runs += 1;
            if cfg.use_curr && mem.stage < 4 && mem.comp_runs % 3 == 0 {
                mem.stage += 1;
                let np = policy_for(mem.stage, cfg.use_curr);
                curr_evt = format!("CURRICULUM stage {} -> {} (comp_runs={} goal_w={:.2} pred_w={:.2} arb_w={:.2} div_mult={:.2})", mem.stage - 1, mem.stage, mem.comp_runs, np.goal_w, np.pred_w, np.arb_w, np.div_mult);
            }
            if m.competence > mem.best_comp {
                mem.best_comp = m.competence;
            }
        }
        out.push_str(&format!("run {} goal={}({:.2}) prog={:.3} stage={} fit={:.1} rooms={} top={:.0}% action={:.3} cons={:.3} surprise={:.3} div={:.1} visits_total={:?}\n", run_id, goal.metric, goal.target, progress(&goal, &m), mem.stage, best_fit, nv, top * 100.0, ep.act_rate, ep.cons_rate, ep.surprise_rate, dscore, mem.visits));
        if !revised.is_empty() {
            out.push_str(&format!("  {}\n", revised));
        }
        if !curr_evt.is_empty() {
            out.push_str(&format!("  {}\n", curr_evt));
        }
        mem.save(&cfg.mem_path);
        if mem.runs % 10 == 0 {
            let (b, a, nb, na) = mem.consolidate();
            mem.save(&cfg.mem_path);
            out.push_str(&format!("  CONSOLIDATE(bytes {} -> {}, nonzero {} -> {})\n", b, a, nb, na));
        }
    }
    let m = metrics(&mem.visits, &mem.hist);
    let cur = mem.goals[mem.active].clone();
    out.push_str(&format!("ACTIVE GOAL {} {} target={:.2} progress={:.3}\n", cur.id, cur.metric, cur.target, progress(&cur, &m)));
    out.push_str(&format!("GOALS history: {}\n", mem.goals.iter().map(|g| format!("{}:{}({:.2})", g.id, g.metric, g.target)).collect::<Vec<_>>().join(" -> ")));
    out.push_str(&format!("METRICS coverage={:.2} balance={:.2} competence={:.2} surprise={:.3} stage={} best_comp={:.3} comp_runs={} pre={:.3} late={:.3} shift={}\n", m.coverage, m.balance, m.competence, m.surprise, mem.stage, mem.best_comp, mem.comp_runs, last_pre, last_late, cfg.shift));
    let long_act = if mem.agg_n > 0 { mem.agg_act / mem.agg_n as f64 } else { 0.0 };
    let long_cons = if mem.agg_n > 0 { mem.agg_cons / mem.agg_n as f64 } else { 0.0 };
    let long_surp = if mem.agg_n > 0 { mem.agg_surp / mem.agg_n as f64 } else { 0.0 };
    out.push_str(&format!("LONGTERM(n={}) action={:.3} cons={:.3} surprise={:.3} mem_bytes={}\n", mem.agg_n, long_act, long_cons, long_surp, mem.serialize().len()));
    out.push_str(&format!("MEMORY persisted: runs={} file={} predict_to_act={} curriculum={}\n", mem.runs, cfg.mem_path, cfg.predict, cfg.use_curr));
    out.push_str("NOTA: persistencia y memoria SIEMPRE (genoma, modelo-de-si, consecuencias, visitas, metas, agregados, historia) + metas auto-revisadas + self-model guia accion + curriculo de dificultad + consolidacion/compactacion. nexus glue, loom/trace intactos. no conciencia.\n");
    if let Some(parent) = Path::new(&cfg.out_path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&cfg.out_path, &out);
    print!("{}", out);
}
