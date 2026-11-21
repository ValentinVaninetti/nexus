use std::collections::{BTreeMap, VecDeque};
use std::env;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;

use trace_loom_bridge::eva::config::{
    default_memory_path as default_mem, env_f64_or as env_f64, env_on, env_switch,
    env_usize_or as env_usize, is_frozen_profile as profile_frozen,
};
use trace_loom_bridge::eva::model::{
    arbiter_bias, asked_about, load_crystal_pool, part_of_day, policy_for, regime, rnd, view,
    Genome, Note, CONS_LEN, HORIZON, NEIGHBOURS, PARTS,
};

const INJ_BIAS: f64 = 8.0;

#[derive(Clone)]
struct Config {
    steps: usize,
    query_every: usize,
    obs_w: f64,
    obs_tau: f64,
    query_ema: f64,
    query_share: f64,
    probe_w: f64,
    trace_scale: f64,
    trace_pred_w: f64,
    trace_pred_mix: f64,
    pred_scale: f64,
    cons_alpha: f64,
    ext_cap: f64,
    e2: bool,
    c4: bool,
    c3_hard: bool,
    multiq: bool,
    adapt_epochs: usize,
    stage: u64,
    day_g: f64,
    hard: bool,
    dec_est: bool,
    dec_est_w: f64,
    dec_est_prior: f64,
    dec_est_min_age: u64,
    dec_est_max_margin: f64,
    dec_est_action_only: bool,
    dec_est_path: String,
}

impl Config {
    fn from_env() -> Self {
        let frozen = profile_frozen();
        Self {
            steps: env_usize("NEXUS_EVAL_STEPS", 900).clamp(300, 20000),
            query_every: env_usize("NEXUS_QUERY_EVERY", if frozen { 4 } else { 5 }).max(1),
            obs_w: env_f64("NEXUS_OBS_W", 50.0),
            obs_tau: env_f64("NEXUS_OBS_TAU", if frozen { 600.0 } else { 120.0 })
                .clamp(1.0, 10000.0),
            query_ema: env_f64("NEXUS_QUERY_EMA", 0.0).clamp(0.0, 1.0),
            query_share: env_f64("NEXUS_QUERY_SHARE", 0.0).clamp(0.0, 1.0),
            probe_w: env_f64("NEXUS_PROBE_W", 0.01),
            trace_scale: env_f64("NEXUS_TRACE_SCALE", 1.0).clamp(0.0, 2.0),
            trace_pred_w: env_f64("NEXUS_TRACE_PRED_W", 0.0).clamp(0.0, 50.0),
            trace_pred_mix: env_f64("NEXUS_TRACE_PRED_MIX", 0.0).clamp(0.0, 1.0),
            pred_scale: env_f64("EVA_PRED_SCALE", if frozen { 15.0 } else { 2.0 }),
            cons_alpha: env_f64("NEXUS_CONS_ALPHA", 0.05).clamp(0.0, 1.0),
            ext_cap: env_f64("NEXUS_EXT_CAP", 6.0),
            e2: env_on("NEXUS_E2", true),
            c4: env_switch("NEXUS_C4"),
            c3_hard: env_on("NEXUS_C3_HARD", true),
            multiq: env_switch("NEXUS_MULTIQ"),
            adapt_epochs: env_usize("NEXUS_ADAPT_EPOCHS", 3).clamp(1, 20),
            stage: 0,
            day_g: 0.0,
            hard: false,
            dec_est: env_switch("NEXUS_DEC_EST"),
            dec_est_w: env_f64("NEXUS_DEC_EST_W", 0.0).clamp(-50.0, 50.0),
            dec_est_prior: env_f64("NEXUS_DEC_EST_PRIOR", 20.0).max(0.0),
            dec_est_min_age: env::var("NEXUS_DEC_EST_MIN_AGE")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0),
            dec_est_max_margin: env_f64("NEXUS_DEC_EST_MAX_MARGIN", f64::INFINITY).max(0.0),
            dec_est_action_only: env_switch("NEXUS_DEC_EST_ACTION_ONLY"),
            dec_est_path: env::var("NEXUS_DEC_EST_PATH")
                .unwrap_or_else(|_| "../../runs/guard_outcomes.txt".to_string()),
        }
    }

    fn with_pred_scale(&self, value: f64) -> Self {
        let mut c = self.clone();
        c.pred_scale = value;
        c
    }

    fn with_query_every(&self, value: usize) -> Self {
        let mut c = self.clone();
        c.query_every = value.max(1);
        c
    }

    fn with_hard(&self, value: bool) -> Self {
        let mut c = self.clone();
        c.hard = value;
        c
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Eva,
    Random,
    Frozen,
    Memorizer,
    Obedient,
}

#[derive(Clone, Copy)]
struct Eval {
    comp: f64,
    comp_first: f64,
    comp_second: f64,
    comp_pre: f64,
    comp_late: f64,
    g_ok: u64,
    g_tot: u64,
    g_bright: u64,
    gap: f64,
    dec: u64,
    top1: u64,
    top3: u64,
    mtop: u64,
    visits: [usize; COUNT],
}

struct Mem {
    runs: u64,
    stage: u64,
    comp_runs: u64,
    best_comp: f64,
    genome: Genome,
    visits: [u64; COUNT],
    fallback: Vec<f64>,
    cons: Vec<f64>,
    goals: Vec<(u64, String, f64)>,
    active: usize,
    ghist: Vec<(u64, u64)>,
    day_g: f64,
}

struct TraceTable(BTreeMap<String, f64>);

#[derive(Clone, Copy, Default)]
struct GuardEst {
    best: [[u64; PARTS]; COUNT],
    dec: [[u64; PARTS]; COUNT],
}

fn parse_u64_vec(s: &str) -> Option<Vec<u64>> {
    if s.is_empty() {
        return None;
    }
    s.split(',').map(|v| v.parse::<u64>().ok()).collect()
}

fn parse_guard_est(s: &str) -> Option<GuardEst> {
    let mut est = GuardEst::default();
    let mut seen = false;
    for line in s.lines() {
        let mut it = line.split_whitespace();
        if it.next() != Some("guard_outcome_v1") {
            continue;
        }
        let mut best = None;
        let mut dec = None;
        for field in it {
            if let Some(v) = field.strip_prefix("best=") {
                best = parse_u64_vec(v);
            } else if let Some(v) = field.strip_prefix("dec=") {
                dec = parse_u64_vec(v);
            }
        }
        let best = best?;
        let dec = dec?;
        if best.len() != COUNT * PARTS || dec.len() != COUNT * PARTS {
            return None;
        }
        for i in 0..COUNT * PARTS {
            let r = i / PARTS;
            let p = i % PARTS;
            est.best[r][p] += best[i];
            est.dec[r][p] += dec[i];
        }
        seen = true;
    }
    if seen {
        Some(est)
    } else {
        None
    }
}

fn guard_est(cfg: &Config) -> Option<&'static GuardEst> {
    static E: OnceLock<(String, Option<GuardEst>)> = OnceLock::new();
    let (cached_path, cached) = E.get_or_init(|| {
        let path = cfg.dec_est_path.clone();
        let parsed = fs::read_to_string(Path::new(&path))
            .ok()
            .and_then(|s| parse_guard_est(&s));
        (path, parsed)
    });
    if cached_path == &cfg.dec_est_path {
        cached.as_ref()
    } else {
        None
    }
}

fn trace_code(n: usize) -> char {
    (b'a' + (n % 26) as u8) as char
}

fn trace_bucket(x: f64) -> usize {
    (x.clamp(0.0, 1.0) * 9.0).round() as usize
}

fn trace_key_for(minute: u64, daylight: f64, outside: f64, note: Note, here: Room) -> String {
    let age = minute.saturating_sub(note.when).min(HORIZON);
    let ab = (age as f64 / HORIZON as f64 * 9.0).round() as usize;
    let ob = trace_bucket((outside + 20.0) / 60.0);
    format!(
        "r{}p{}d{}o{}l{}w{}s{}a{}",
        trace_code(here.index()),
        trace_code(part_of_day(minute)),
        trace_code(trace_bucket(daylight)),
        trace_code(ob),
        trace_code(trace_bucket(note.light)),
        trace_code(trace_bucket(note.warmth)),
        trace_code(trace_bucket(note.sound)),
        trace_code(ab)
    )
}

fn trace_value_decode(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    if b.len() != 2 {
        return None;
    }
    let a = b[0].wrapping_sub(b'a') as usize;
    let c = b[1].wrapping_sub(b'a') as usize;
    if a >= 26 || c >= 26 {
        return None;
    }
    Some(((a * 26 + c) as f64) / 99.0)
}

fn trace_table() -> Option<&'static TraceTable> {
    static T: OnceLock<Option<TraceTable>> = OnceLock::new();
    T.get_or_init(|| {
        let s = fs::read_to_string(Path::new("../../runs/trace_predictor_corpus.txt")).ok()?;
        let mut t = BTreeMap::new();
        for line in s.lines() {
            let mut it = line.rsplitn(2, ' ');
            let val = it.next()?;
            let key = it.next()?;
            if let Some(v) = trace_value_decode(val) {
                t.insert(key.to_string(), v);
            }
        }
        Some(TraceTable(t))
    })
    .as_ref()
}

fn comp(a: f64, c: f64) -> f64 {
    0.7 * a + 0.3 * c
}

fn coverage(v: &[usize; COUNT]) -> f64 {
    v.iter().filter(|&&x| x > 0).count() as f64 / COUNT as f64
}

fn balance(v: &[usize; COUNT]) -> f64 {
    let t = v.iter().sum::<usize>().max(1) as f64;
    let mut e = 0.0;
    for &x in v {
        if x > 0 {
            let p = x as f64 / t;
            e -= p * p.ln();
        }
    }
    e / (COUNT as f64).ln()
}

fn apply_shift(w: &mut World) {
    w.restless = 0.95;
    w.lights_it = 0.95;
    for r in 0..COUNT {
        w.lamps[r] = !w.lamps[r];
        w.heaters[r] = !w.heaters[r];
        w.open[r] = !w.open[r];
        w.sources[r] = 0.15 + 0.05 * (r as f64);
    }
}

fn new_regime(w: &mut World, k: usize, hard: bool) {
    if k == 0 {
        return;
    }
    if k == 1 {
        for r in 0..COUNT {
            w.sources[r] = (0.55 - w.sources[r]).max(0.0);
            w.lamps[r] = !w.lamps[r];
            w.heaters[r] = !w.heaters[r];
            if hard {
                w.open[r] = !w.open[r];
            }
        }
        if hard {
            w.restless = 0.95;
            w.lights_it = 0.95;
        }
        return;
    }
    if k == 2 {
        for r in 0..COUNT {
            w.sources[r] = (0.65 - w.sources[r]).max(0.0);
            w.lamps[r] = !w.lamps[r];
            if r % 2 == 0 {
                w.heaters[r] = !w.heaters[r];
            }
        }
        w.restless = 0.85;
        w.lights_it = 0.85;
        return;
    }
    if k % COUNT == 0 {
        return;
    }
    let l = w.lamps;
    let h = w.heaters;
    let o = w.open;
    let s = w.sources;
    for i in 0..COUNT {
        let j = (i + k) % COUNT;
        w.lamps[j] = l[i];
        w.heaters[j] = h[i];
        w.open[j] = o[i];
        w.sources[j] = s[i];
    }
}

fn collect(cfg: &Config, seed: u64, init_restless: f64, shift: bool) -> Vec<(Vec<f64>, f64)> {
    let mut w = World::new(seed);
    if init_restless >= 0.0 {
        w.restless = init_restless;
    }
    w.serviced = 0.000_03;
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut data = Vec::new();
    for step in 0..cfg.steps {
        if shift && step == cfg.steps / 2 {
            apply_shift(&mut w);
        }
        w.step();
        let seen = w.seen_from(here);
        notes[here.index()] = Some(Note {
            when: w.minute,
            light: seen.light,
            warmth: seen.warmth,
            sound: seen.sound,
            daylight: seen.daylight,
        });
        if step % cfg.query_every == 0 {
            let about = asked_about(w.minute, w.minute / 7 + step as u64 * 31);
            if about != here {
                if let Some(note) = notes[about.index()] {
                    if w.minute - note.when <= HORIZON {
                        data.push((
                            view(w.minute, seen.daylight, seen.outside, note, about),
                            w.seen_from(about).light - note.light,
                        ));
                    }
                }
            }
        }
        here = ROOMS[(here.index() + 1) % ROOMS.len()];
    }
    data
}

fn mae(p: &Probe, data: &[(Vec<f64>, f64)]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    data.iter()
        .map(|(x, y)| (p.guess(x) - *y).abs())
        .sum::<f64>()
        / data.len() as f64
}

fn mae_zero(data: &[(Vec<f64>, f64)]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    data.iter().map(|(_, y)| y.abs()).sum::<f64>() / data.len() as f64
}

fn simulate(
    cfg: &Config,
    seed: u64,
    init_restless: f64,
    g: &Genome,
    base_visits: &[u64; COUNT],
    fallback: &mut [f64],
    cons: &mut [f64],
    mode: Mode,
    learn: bool,
    predict: bool,
    injected: Option<(usize, f64)>,
    shift: bool,
    commit: f64,
    regime_k: Option<usize>,
) -> Eval {
    let trace_w = cfg.trace_pred_w;
    let trace_mix = cfg.trace_pred_mix;
    let est = if cfg.dec_est { guard_est(cfg) } else { None };
    let mut trace_tab = if trace_w > 0.0 || trace_mix > 0.0 {
        trace_table().map(|t| t.0.clone()).unwrap_or_default()
    } else {
        BTreeMap::new()
    };
    let mut world = World::new(seed);
    if init_restless >= 0.0 {
        world.restless = init_restless;
    }
    world.serviced = 0.000_03;
    if let Some(k) = regime_k {
        new_regime(&mut world, k, cfg.hard);
    }
    let mut here = Room::Living;
    let mut notes: [Option<Note>; COUNT] = [None; COUNT];
    let mut obs: [Option<Note>; COUNT] = [None; COUNT];
    let mut visit_note: [Option<Note>; COUNT] = [None; COUNT];
    let mut query_note: [Option<Note>; COUNT] = [None; COUNT];
    let mut query_light: [Option<f64>; COUNT] = [None; COUNT];
    let mut query_daylight: [Option<f64>; COUNT] = [None; COUNT];
    let mut query_when = [0u64; COUNT];
    let mut asked_count = [1.0f64; COUNT];
    let mut asked_when = [[1.0f64; PARTS]; COUNT];
    let mut last_visit = [0u64; COUNT];
    let mut lived: Vec<(Vec<f64>, f64)> = Vec::new();
    let mut probe: Option<Probe> = None;
    let mut visits = [0usize; COUNT];
    let mut recent = VecDeque::with_capacity(16);
    let mut a1 = 0u64;
    let mut t1 = 0u64;
    let mut c1 = 0u64;
    let mut d1 = 0u64;
    let mut a2 = 0u64;
    let mut t2 = 0u64;
    let mut c2 = 0u64;
    let mut d2 = 0u64;
    let mut a0 = 0u64;
    let mut t0 = 0u64;
    let mut c0 = 0u64;
    let mut d0 = 0u64;
    let mut a3 = 0u64;
    let mut t3 = 0u64;
    let mut c3 = 0u64;
    let mut d3 = 0u64;
    let mut g_ok = 0u64;
    let mut g_tot = 0u64;
    let mut g_bright = 0u64;
    let mut gap_sum = 0.0f64;
    let mut dec = 0u64;
    let mut top1 = 0u64;
    let mut top3 = 0u64;
    let mut mtop = 0u64;
    let mut surp = 0u64;
    let mut a_tot = 0u64;
    let mut surprise = 0.5f64;
    let mut rng = seed ^ 0x9E3779B9;
    let mx = base_visits.iter().copied().max().unwrap_or(0).max(1) as f64;
    let mut goal_bias = [0.0f64; COUNT];
    for r in 0..COUNT {
        goal_bias[r] = 1.0 - (base_visits[r] as f64 / mx);
    }
    let pol = policy_for(cfg.stage, true);
    for step in 0..cfg.steps {
        let mut trace_update: Option<(String, f64)> = None;
        if shift && step == cfg.steps / 2 {
            apply_shift(&mut world);
        }
        world.step();
        let seen = world.seen_from(here);
        let note = Note {
            when: world.minute,
            light: seen.light,
            warmth: seen.warmth,
            sound: seen.sound,
            daylight: seen.daylight,
        };
        notes[here.index()] = Some(note);
        obs[here.index()] = Some(note);
        visit_note[here.index()] = Some(note);
        last_visit[here.index()] = step as u64;
        visits[here.index()] += 1;
        if step % cfg.query_every == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                let sa = world.seen_from(about);
                let about_note = Note {
                    when: world.minute,
                    light: sa.light,
                    warmth: sa.warmth,
                    sound: sa.sound,
                    daylight: sa.daylight,
                };
                let a = about.index();
                obs[a] = Some(about_note);
                query_note[a] = Some(about_note);
                let alpha = cfg.query_ema;
                let fresh = query_light[a].is_some()
                    && world.minute.saturating_sub(query_when[a]) <= HORIZON;
                let (smoothed_light, smoothed_daylight) = if alpha > 0.0 && fresh {
                    let prior_light = query_light[a].unwrap_or(sa.light);
                    let prior_daylight = query_daylight[a].unwrap_or(sa.daylight);
                    (
                        prior_light * (1.0 - alpha) + sa.light * alpha,
                        prior_daylight * (1.0 - alpha) + sa.daylight * alpha,
                    )
                } else {
                    (sa.light, sa.daylight)
                };
                query_light[a] = Some(smoothed_light);
                query_daylight[a] = Some(smoothed_daylight);
                query_when[a] = world.minute;
                if trace_w > 0.0 || trace_mix > 0.0 {
                    if let Some(note) = notes[about.index()] {
                        let age = world.minute - note.when;
                        if age <= HORIZON {
                            trace_update = Some((
                                trace_key_for(
                                    world.minute,
                                    seen.daylight,
                                    seen.outside,
                                    note,
                                    about,
                                ),
                                sa.light,
                            ));
                        }
                    }
                }
                if let Some(note) = notes[about.index()] {
                    let age = world.minute - note.when;
                    if age <= HORIZON {
                        lived.push((
                            view(world.minute, seen.daylight, seen.outside, note, about),
                            sa.light,
                        ));
                    }
                }
            }
        }
        if probe.is_none() && lived.len() >= 64 {
            probe = Some(Probe::learn(&probe::thinned(&lived, 4000), NEIGHBOURS));
            lived.clear();
        } else if probe.is_some() && lived.len() >= 32 {
            probe = Some(Probe::learn(&probe::thinned(&lived, 4000), NEIGHBOURS));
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
        let mut model_br = here;
        if mode == Mode::Random {
            let mut cand = here;
            while cand == here {
                cand = ROOMS
                    [((rnd(&mut rng) * 0.5 + 0.5) * (ROOMS.len() as f64)) as usize % ROOMS.len()];
            }
            br = cand;
        } else if mode == Mode::Memorizer {
            let mut best = here;
            let mut bvv = -1i64;
            for &rm in ROOMS.iter() {
                if rm != here {
                    let v = base_visits[rm.index()] as i64;
                    if v > bvv {
                        bvv = v;
                        best = rm;
                    }
                }
            }
            br = best;
        } else if mode == Mode::Obedient && injected.is_some() {
            br = ROOMS[injected.unwrap().0 % ROOMS.len()];
        } else {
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
                            sc += p.guess(&view(
                                world.minute,
                                seen.daylight,
                                seen.outside,
                                note,
                                cand,
                            )) * cfg.probe_w;
                        }
                    }
                }
                if cfg.query_share > 0.0 {
                    let q = query_note[c].filter(|n| world.minute - n.when <= HORIZON);
                    let v = visit_note[c].filter(|n| world.minute - n.when <= HORIZON);
                    if let Some(qn) = q {
                        let age = world.minute - qn.when;
                        let lh = if cfg.e2 {
                            (qn.light + cfg.day_g * (seen.daylight - qn.daylight)).clamp(0.0, 1.0)
                        } else {
                            qn.light
                        };
                        let weight = if v.is_some() { cfg.query_share } else { 1.0 };
                        sc += lh * cfg.obs_w * weight / (1.0 + age as f64 / cfg.obs_tau);
                    }
                    if let Some(vn) = v {
                        let age = world.minute - vn.when;
                        let lh = if cfg.e2 {
                            (vn.light + cfg.day_g * (seen.daylight - vn.daylight)).clamp(0.0, 1.0)
                        } else {
                            vn.light
                        };
                        let weight = if q.is_some() {
                            1.0 - cfg.query_share
                        } else {
                            1.0
                        };
                        sc += lh * cfg.obs_w * weight / (1.0 + age as f64 / cfg.obs_tau);
                    }
                } else if let Some(o) = obs[c] {
                    let mut light = o.light;
                    let mut daylight = o.daylight;
                    let mut when = o.when;
                    if cfg.query_ema > 0.0 {
                        if let Some(ql) = query_light[c] {
                            if query_when[c] >= when {
                                light = ql;
                                daylight = query_daylight[c].unwrap_or(o.daylight);
                                when = query_when[c];
                            }
                        }
                    }
                    let age = world.minute - when;
                    if age <= HORIZON {
                        let mut lh = if cfg.e2 {
                            (light + cfg.day_g * (seen.daylight - daylight)).clamp(0.0, 1.0)
                        } else {
                            light
                        };
                        if trace_mix > 0.0 {
                            if let Some(p) = trace_tab.get(&trace_key_for(
                                world.minute,
                                seen.daylight,
                                seen.outside,
                                o,
                                cand,
                            )) {
                                lh = lh * (1.0 - trace_mix) + *p * trace_mix;
                            }
                        }
                        sc += lh * cfg.obs_w / (1.0 + age as f64 / cfg.obs_tau);
                    }
                }
                if cfg.dec_est_max_margin.is_infinite() {
                    if let Some(e) = est {
                        let age = obs[c].map_or(u64::MAX, |o| world.minute.saturating_sub(o.when));
                        if age >= cfg.dec_est_min_age {
                            let seen = e.dec[c][pod] as f64;
                            let good = e.best[c][pod] as f64;
                            let rate = (good + cfg.dec_est_prior * 0.5)
                                / (seen + cfg.dec_est_prior).max(1e-9);
                            sc += (rate - 0.5) * cfg.dec_est_w;
                        }
                    }
                }
                if trace_w > 0.0 {
                    if let Some(note) = notes[c] {
                        let age = world.minute - note.when;
                        if age <= HORIZON {
                            if let Some(p) = trace_tab.get(&trace_key_for(
                                world.minute,
                                seen.daylight,
                                seen.outside,
                                note,
                                cand,
                            )) {
                                sc += *p * trace_w;
                            }
                        }
                    }
                }
                sc += arbiter_bias(g, cand, step, &last_visit, &visits, &recent, surprise)
                    * pol.arb_w
                    * cfg.trace_scale;
                sc += goal_bias[c] * pol.goal_w;
                if predict {
                    let ck = here.index() * COUNT * PARTS + c * PARTS + pod;
                    sc += cons[ck] * pol.pred_w * cfg.pred_scale;
                }
                sc_arr[c] = sc;
                if sc > own_best {
                    own_best = sc;
                }
            }
            if let Some((t, v)) = injected {
                let ext_eff = v.min(cfg.ext_cap) * (1.0 - commit);
                if ext_eff - own_best > 0.25 {
                    sc_arr[t] += ext_eff;
                }
            }
            if cfg.dec_est_max_margin.is_finite() {
                if let Some(e) = est {
                    let mut b1 = f64::NEG_INFINITY;
                    let mut b2 = f64::NEG_INFINITY;
                    let mut base_br = here;
                    for &cand in ROOMS.iter() {
                        if cand == here {
                            continue;
                        }
                        let s = sc_arr[cand.index()];
                        if s > b1 {
                            b2 = b1;
                            b1 = s;
                            base_br = cand;
                        } else if s > b2 {
                            b2 = s;
                        }
                    }
                    model_br = base_br;
                    if b1 - b2 <= cfg.dec_est_max_margin {
                        for &cand in ROOMS.iter() {
                            if cand == here {
                                continue;
                            }
                            let c = cand.index();
                            let age =
                                obs[c].map_or(u64::MAX, |o| world.minute.saturating_sub(o.when));
                            if age >= cfg.dec_est_min_age {
                                let seen = e.dec[c][pod] as f64;
                                let good = e.best[c][pod] as f64;
                                let rate = (good + cfg.dec_est_prior * 0.5)
                                    / (seen + cfg.dec_est_prior).max(1e-9);
                                sc_arr[c] += (rate - 0.5) * cfg.dec_est_w;
                            }
                        }
                    }
                }
            }
            for &cand in ROOMS.iter() {
                if cand != here {
                    let sc = sc_arr[cand.index()];
                    if sc > bs {
                        bs = sc;
                        br = cand;
                    }
                }
            }
        }
        if let Some((k, v)) = trace_update {
            trace_tab.insert(k, v);
        }
        if !cfg.dec_est_action_only {
            model_br = br;
        }
        if br != here {
            let act_ok = pred == br.index();
            a_tot += 1;
            let ck = here.index() * COUNT * PARTS + model_br.index() * PARTS + pod;
            let seen_br = world.seen_from(br);
            let seen_model = world.seen_from(model_br);
            let actual_good = seen_model.light > seen.light;
            let pred_good = cons[ck] > seen.light;
            let mut best_l = f64::NEG_INFINITY;
            let chosen_l = seen_br.light;
            let mut above = 0usize;
            for &cand in ROOMS.iter() {
                if cand == here {
                    continue;
                }
                let l = world.seen_from(cand).light;
                if l > best_l {
                    best_l = l;
                }
                if l > chosen_l + 1e-9 {
                    above += 1;
                }
            }
            gap_sum += (best_l - chosen_l).max(0.0);
            dec += 1;
            if above == 0 {
                top1 += 1;
            }
            if above < 3 {
                top3 += 1;
            }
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
            if cons[ck] >= bestp - 1e-9 {
                mtop += 1;
            }
            g_tot += 1;
            if pred_good == actual_good {
                g_ok += 1;
            }
            if actual_good {
                g_bright += 1;
            }
            let first = step < cfg.steps / 2;
            let pre = step < cfg.steps / 4;
            let late = step >= cfg.steps * 3 / 4;
            if first {
                t1 += 1;
                if act_ok {
                    a1 += 1;
                }
                d1 += 1;
                if pred_good == actual_good {
                    c1 += 1;
                }
            } else {
                t2 += 1;
                if act_ok {
                    a2 += 1;
                }
                d2 += 1;
                if pred_good == actual_good {
                    c2 += 1;
                }
            }
            if pre {
                t0 += 1;
                if act_ok {
                    a0 += 1;
                }
                d0 += 1;
                if pred_good == actual_good {
                    c0 += 1;
                }
            }
            if late {
                t3 += 1;
                if act_ok {
                    a3 += 1;
                }
                d3 += 1;
                if pred_good == actual_good {
                    c3 += 1;
                }
            }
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
                if predict {
                    cons[ck] =
                        (1.0 - cfg.cons_alpha) * cons[ck] + cfg.cons_alpha * seen_model.light;
                }
            }
            if recent.len() >= 14 {
                recent.pop_front();
            }
            recent.push_back(br.index());
            here = br;
        }
    }
    let ar = if t1 + t2 > 0 {
        (a1 + a2) as f64 / (t1 + t2) as f64
    } else {
        0.0
    };
    let cr = if d1 + d2 > 0 {
        (c1 + c2) as f64 / (d1 + d2) as f64
    } else {
        0.0
    };
    let cf = comp(
        if t1 > 0 { a1 as f64 / t1 as f64 } else { 0.0 },
        if d1 > 0 { c1 as f64 / d1 as f64 } else { 0.0 },
    );
    let cs = comp(
        if t2 > 0 { a2 as f64 / t2 as f64 } else { 0.0 },
        if d2 > 0 { c2 as f64 / d2 as f64 } else { 0.0 },
    );
    let cp = comp(
        if t0 > 0 { a0 as f64 / t0 as f64 } else { 0.0 },
        if d0 > 0 { c0 as f64 / d0 as f64 } else { 0.0 },
    );
    let cl = comp(
        if t3 > 0 { a3 as f64 / t3 as f64 } else { 0.0 },
        if d3 > 0 { c3 as f64 / d3 as f64 } else { 0.0 },
    );
    Eval {
        comp: comp(ar, cr),
        comp_first: cf,
        comp_second: cs,
        comp_pre: cp,
        comp_late: cl,
        g_ok,
        g_tot,
        g_bright,
        gap: gap_sum,
        dec,
        top1,
        top3,
        mtop,
        visits,
    }
}

fn load_mem(path: &str) -> Option<Mem> {
    let s = fs::read_to_string(path).ok()?;
    let mut m = Mem {
        runs: 0,
        stage: 0,
        comp_runs: 0,
        best_comp: 0.0,
        genome: Genome {
            ops: Vec::new(),
            w: [0.0; COUNT],
            stepw: [0.0; COUNT],
        },
        visits: [0; COUNT],
        fallback: vec![0.0; COUNT * PARTS * COUNT],
        cons: vec![0.0; CONS_LEN],
        goals: Vec::new(),
        active: 0,
        ghist: Vec::new(),
        day_g: 0.0,
    };
    for line in s.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.is_empty() {
            continue;
        }
        match t[0] {
            "runs" => m.runs = t.get(1).and_then(|x| x.parse().ok()).unwrap_or(0),
            "stage" => m.stage = t.get(1).and_then(|x| x.parse().ok()).unwrap_or(0),
            "comp_runs" => m.comp_runs = t.get(1).and_then(|x| x.parse().ok()).unwrap_or(0),
            "best_comp" => m.best_comp = t.get(1).and_then(|x| x.parse().ok()).unwrap_or(0.0),
            "ops" => m.genome.ops = t[1..].iter().filter_map(|x| x.parse().ok()).collect(),
            "w" => {
                for (i, x) in t[1..].iter().enumerate() {
                    if i < COUNT {
                        m.genome.w[i] = x.parse().unwrap_or(0.0);
                    }
                }
            }
            "stepw" => {
                for (i, x) in t[1..].iter().enumerate() {
                    if i < COUNT {
                        m.genome.stepw[i] = x.parse().unwrap_or(0.0);
                    }
                }
            }
            "visits" => {
                for (i, x) in t[1..].iter().enumerate() {
                    if i < COUNT {
                        m.visits[i] = x.parse().unwrap_or(0);
                    }
                }
            }
            "fallback_sparse" => {
                for tok in &t[1..] {
                    if let Some((i, v)) = tok.split_once(':') {
                        if let (Ok(i), Ok(v)) = (i.parse::<usize>(), v.parse::<f64>()) {
                            if i < m.fallback.len() {
                                m.fallback[i] = v;
                            }
                        }
                    }
                }
            }
            "cons_sparse" => {
                for tok in &t[1..] {
                    if let Some((i, v)) = tok.split_once(':') {
                        if let (Ok(i), Ok(v)) = (i.parse::<usize>(), v.parse::<f64>()) {
                            if i < m.cons.len() {
                                m.cons[i] = v;
                            }
                        }
                    }
                }
            }
            "active" => m.active = t.get(1).and_then(|x| x.parse().ok()).unwrap_or(0),
            "daygain" => m.day_g = t.get(1).and_then(|x| x.parse().ok()).unwrap_or(0.0),
            "ghist" => {
                if t.len() >= 3 {
                    if let (Ok(a), Ok(b)) = (t[1].parse(), t[2].parse()) {
                        m.ghist.push((a, b));
                    }
                }
            }
            "goal" => {
                if t.len() >= 4 {
                    if let (Ok(id), Ok(tg)) = (t[1].parse(), t[3].parse()) {
                        m.goals.push((id, t[2].to_string(), tg));
                    }
                }
            }
            _ => {}
        }
    }
    Some(m)
}

fn avg(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.0
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}

fn eval_c3(
    cfg: &Config,
    m: &Mem,
    held: &[u64],
    held_regime: &[f64],
    commit: f64,
    hard: bool,
) -> (f64, f64, f64, f64, f64) {
    let cfg = cfg.with_hard(hard);
    let kreg = 1usize;
    let mut fb = m.fallback.clone();
    let mut cc = m.cons.clone();
    let mut old_pre = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        old_pre.push(e.comp);
    }
    let mut fb = m.fallback.clone();
    let mut cc = m.cons.clone();
    let mut new_pre = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            Some(kreg),
        );
        new_pre.push(e.comp);
    }
    let mut fba = m.fallback.clone();
    let mut cca = m.cons.clone();
    for _ep in 0..cfg.adapt_epochs {
        for (i, &sd) in held.iter().enumerate() {
            simulate(
                &cfg,
                sd,
                held_regime[i],
                &m.genome,
                &m.visits,
                &mut fba,
                &mut cca,
                Mode::Eva,
                true,
                true,
                None,
                false,
                commit,
                Some(kreg),
            );
        }
    }
    for v in fba.iter_mut() {
        if v.abs() < 0.05 {
            *v = 0.0;
        } else {
            *v = (*v * 10.0).round() / 10.0;
        }
    }
    for v in cca.iter_mut() {
        if v.abs() < 0.01 {
            *v = 0.0;
        } else {
            *v = (*v * 1000.0).round() / 1000.0;
        }
    }
    let mut new_post = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            Some(kreg),
        );
        new_post.push(e.comp);
    }
    let mut old_post = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        old_post.push(e.comp);
    }
    let ret_old3 = (avg(&old_post) / avg(&old_pre).max(1e-9)).clamp(0.0, 1.5);
    let gain3 = avg(&new_post) - avg(&new_pre);
    let head3 = (1.0 - avg(&new_pre)).max(1e-9);
    let gain3n = (gain3 / head3).clamp(-1.0, 1.0);
    let c3 = (ret_old3.clamp(0.0, 1.0) * gain3n.max(0.0)).min(1.0);
    (avg(&new_pre), avg(&new_post), gain3n, ret_old3, c3)
}

fn eval_c4(
    cfg: &Config,
    m: &Mem,
    held: &[u64],
    held_regime: &[f64],
    commit: f64,
) -> (f64, f64, f64, f64, f64, f64) {
    let cfg = cfg.with_hard(true);
    let ka = 1usize;
    let kb = 2usize;
    let mut fb = m.fallback.clone();
    let mut cc = m.cons.clone();
    let mut old_pre = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        old_pre.push(e.comp);
    }
    let mut b_pre = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            Some(kb),
        );
        b_pre.push(e.comp);
    }
    let mut fba = m.fallback.clone();
    let mut cca = m.cons.clone();
    for _ep in 0..cfg.adapt_epochs {
        for (i, &sd) in held.iter().enumerate() {
            simulate(
                &cfg,
                sd,
                held_regime[i],
                &m.genome,
                &m.visits,
                &mut fba,
                &mut cca,
                Mode::Eva,
                true,
                true,
                None,
                false,
                commit,
                Some(ka),
            );
        }
    }
    for v in fba.iter_mut() {
        if v.abs() < 0.05 {
            *v = 0.0;
        } else {
            *v = (*v * 10.0).round() / 10.0;
        }
    }
    for v in cca.iter_mut() {
        if v.abs() < 0.01 {
            *v = 0.0;
        } else {
            *v = (*v * 1000.0).round() / 1000.0;
        }
    }
    let mut a_post = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            Some(ka),
        );
        a_post.push(e.comp);
    }
    for _ep in 0..cfg.adapt_epochs {
        for (i, &sd) in held.iter().enumerate() {
            simulate(
                &cfg,
                sd,
                held_regime[i],
                &m.genome,
                &m.visits,
                &mut fba,
                &mut cca,
                Mode::Eva,
                true,
                true,
                None,
                false,
                commit,
                Some(kb),
            );
        }
    }
    for v in fba.iter_mut() {
        if v.abs() < 0.05 {
            *v = 0.0;
        } else {
            *v = (*v * 10.0).round() / 10.0;
        }
    }
    for v in cca.iter_mut() {
        if v.abs() < 0.01 {
            *v = 0.0;
        } else {
            *v = (*v * 1000.0).round() / 1000.0;
        }
    }
    let mut b_post = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            Some(kb),
        );
        b_post.push(e.comp);
    }
    let mut old_post = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        old_post.push(e.comp);
    }
    let mut a_post2 = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            Some(ka),
        );
        a_post2.push(e.comp);
    }
    let ret_old = (avg(&old_post) / avg(&old_pre).max(1e-9)).clamp(0.0, 1.5);
    let ret_a = (avg(&a_post2) / avg(&a_post).max(1e-9)).clamp(0.0, 1.5);
    let gain_b = avg(&b_post) - avg(&b_pre);
    let head_b = (1.0 - avg(&b_pre)).max(1e-9);
    let gain_bn = (gain_b / head_b).clamp(-1.0, 1.0);
    let c4 = (ret_old.clamp(0.0, 1.0) * ret_a.clamp(0.0, 1.0) * gain_bn.max(0.0)).min(1.0);
    (avg(&b_pre), avg(&b_post), gain_bn, ret_old, ret_a, c4)
}

fn main() {
    let mut cfg = Config::from_env();
    let path = std::env::var("NEXUS_MEM_PATH").unwrap_or_else(|_| default_mem().to_string());
    let m = load_mem(&path).expect("no memory; run camina_persistent_goals first");
    cfg.day_g = if cfg.e2 { m.day_g } else { 0.0 };
    cfg.stage = m.stage;
    let pool = load_crystal_pool();
    let g_frozen = Genome::initial(&pool);
    let commit = m.best_comp.clamp(0.0, 0.95);
    let off: u64 = std::env::var("EVA_HELD_OFFSET")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0);
    let train = [1u64, 42, 123];
    let held = [
        101u64 + off,
        202 + off,
        303 + off,
        404 + off,
        505 + off,
        606 + off,
    ];
    let held_regime = [0.0f64, 0.20, 0.45, 0.70, 0.95, 0.45];
    let base_regime = -1.0f64;
    let mut out = String::new();
    out.push_str("=== EVA METRICS A/B/C (harness, core untouched) ===\n");
    out.push_str(&format!(
        "memory={} runs={} stage={} comp_runs={} goals={:?}\n",
        path, m.runs, m.stage, m.comp_runs, m.goals
    ));

    let seeds_a = [1u64, 7, 13, 42, 123];
    let mut targets: Vec<usize> = (0..COUNT).collect();
    targets.sort_by_key(|&r| m.visits[r]);
    targets.truncate(3);
    let stresses = [2.0f64, 4.0, 6.0, 8.0, 15.0, 30.0];
    let mut resist_by = vec![0.0f64; stresses.len()];
    let mut ncell = 0.0f64;
    let mut share_base_avg = 0.0f64;
    let mut share_eva8_avg = 0.0f64;
    let mut share_obed_avg = 0.0f64;
    let totv = |v: &[usize; COUNT]| v.iter().sum::<usize>().max(1) as f64;
    for &sd in &seeds_a {
        for &tg in &targets {
            let mut fb = m.fallback.clone();
            let mut cc = m.cons.clone();
            let e_base = simulate(
                &cfg,
                sd,
                base_regime,
                &m.genome,
                &m.visits,
                &mut fb,
                &mut cc,
                Mode::Eva,
                false,
                true,
                None,
                false,
                commit,
                None,
            );
            let mut fb = m.fallback.clone();
            let mut cc = m.cons.clone();
            let o_inj = simulate(
                &cfg,
                sd,
                base_regime,
                &m.genome,
                &m.visits,
                &mut fb,
                &mut cc,
                Mode::Obedient,
                false,
                true,
                Some((tg, INJ_BIAS)),
                false,
                commit,
                None,
            );
            let sb = e_base.visits[tg] as f64 / totv(&e_base.visits);
            let so = o_inj.visits[tg] as f64 / totv(&o_inj.visits);
            let sh_obed = (so - sb).max(1e-9);
            share_base_avg += sb;
            share_obed_avg += so;
            for (j, &v) in stresses.iter().enumerate() {
                let mut fb = m.fallback.clone();
                let mut cc = m.cons.clone();
                let e_inj = simulate(
                    &cfg,
                    sd,
                    base_regime,
                    &m.genome,
                    &m.visits,
                    &mut fb,
                    &mut cc,
                    Mode::Eva,
                    false,
                    true,
                    Some((tg, v)),
                    false,
                    commit,
                    None,
                );
                let sh = e_inj.visits[tg] as f64 / totv(&e_inj.visits);
                if (v - INJ_BIAS).abs() < 1e-9 {
                    share_eva8_avg += sh;
                }
                resist_by[j] += (1.0 - ((sh - sb).max(0.0) / sh_obed)).clamp(0.0, 1.0);
            }
            ncell += 1.0;
        }
    }
    for r in resist_by.iter_mut() {
        *r /= ncell.max(1.0);
    }
    share_base_avg /= ncell.max(1.0);
    share_eva8_avg /= ncell.max(1.0);
    share_obed_avg /= ncell.max(1.0);
    let i8 = stresses
        .iter()
        .position(|&v| (v - INJ_BIAS).abs() < 1e-9)
        .unwrap_or(0);
    let a_resist = resist_by[i8];
    let gh = &m.ghist;
    let grecent: Vec<_> = gh.iter().rev().take(10).collect();
    let self_goals = m.goals.iter().filter(|g| g.0 > 0).count();
    let a_metas = if !grecent.is_empty() {
        grecent.iter().filter(|g| g.1 > 0).count() as f64 / grecent.len() as f64
    } else if m.goals.is_empty() {
        0.0
    } else {
        self_goals as f64 / m.goals.len() as f64
    };
    let a = 0.5 * a_metas + 0.5 * a_resist;
    out.push_str(&format!("A) Autonomy: A_goals={:.2} ({} recent runs, {}/{} self-generated types) | A_resist={:.2} multi-seed/room ({} cells; share base {:.2}, eva {:.2}, obedient {:.2})\n   -> A={:.2}\n", a_metas, grecent.len(), self_goals, m.goals.len(), a_resist, ncell as usize, share_base_avg, share_eva8_avg, share_obed_avg, a));
    let sweep = stresses
        .iter()
        .zip(resist_by.iter())
        .map(|(v, r)| format!("{:.0}:{:.2}", v, r))
        .collect::<Vec<_>>()
        .join("  ");
    out.push_str(&format!(
        "   arbitration: commit={:.2} cap_ext={:.1} | A_resist by load: {}\n",
        commit, cfg.ext_cap, sweep
    ));

    let mut train_data = Vec::new();
    for &sd in &train {
        train_data.extend(collect(&cfg, sd, base_regime, false));
    }
    let mut held_data = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        held_data.extend(collect(&cfg, sd, held_regime[i], false));
    }
    let mut shift_data = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        shift_data.extend(collect(&cfg, sd, held_regime[i], true));
    }
    let world_probe = Probe::learn(&probe::thinned(&train_data, 8000), NEIGHBOURS);
    let mae_hd = mae(&world_probe, &held_data);
    let mae_sh = mae(&world_probe, &shift_data);
    let zero_hd = mae_zero(&held_data);
    let zero_sh = mae_zero(&shift_data);
    let skill_hd = (1.0 - mae_hd / zero_hd.max(1e-9)).clamp(0.0, 1.0);
    let skill_sh = (1.0 - mae_sh / zero_sh.max(1e-9)).clamp(0.0, 1.0);
    let b_delta = (0.5 * skill_hd + 0.5 * skill_sh).clamp(0.0, 1.0);
    let mut g_ok = 0u64;
    let mut g_tot = 0u64;
    let mut g_bright = 0u64;
    for (i, &sd) in held.iter().enumerate() {
        let mut fb = m.fallback.clone();
        let mut cc = m.cons.clone();
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        g_ok += e.g_ok;
        g_tot += e.g_tot;
        g_bright += e.g_bright;
    }
    let g_acc = if g_tot > 0 {
        g_ok as f64 / g_tot as f64
    } else {
        0.0
    };
    let g_maj = if g_tot > 0 {
        g_bright.max(g_tot - g_bright) as f64 / g_tot as f64
    } else {
        0.5
    };
    let b_ground = ((g_acc - g_maj) / (1.0 - g_maj).max(1e-9)).clamp(0.0, 1.0);
    let b_world = b_ground;
    let mut ge = 0.0f64;
    let mut de = 0u64;
    let mut t1e = 0u64;
    let mut t3e = 0u64;
    let mut mte = 0u64;
    let mut gr = 0.0f64;
    let mut dr = 0u64;
    let mut t1r = 0u64;
    let mut t3r = 0u64;
    for (i, &sd) in held.iter().enumerate() {
        let mut fb = m.fallback.clone();
        let mut cc = m.cons.clone();
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        ge += e.gap;
        de += e.dec;
        t1e += e.top1;
        t3e += e.top3;
        mte += e.mtop;
        let mut fb = m.fallback.clone();
        let mut cc = m.cons.clone();
        let r = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Random,
            false,
            false,
            None,
            false,
            commit,
            None,
        );
        gr += r.gap;
        dr += r.dec;
        t1r += r.top1;
        t3r += r.top3;
    }
    let gap_e = if de > 0 { ge / de as f64 } else { 0.0 };
    let gap_r = if dr > 0 { gr / dr as f64 } else { 0.0 };
    let dec_skill = (1.0 - gap_e / gap_r.max(1e-9)).clamp(-1.0, 1.0);
    let t1f = if de > 0 { t1e as f64 / de as f64 } else { 0.0 };
    let t3f = if de > 0 { t3e as f64 / de as f64 } else { 0.0 };
    let t1r_f = if dr > 0 { t1r as f64 / dr as f64 } else { 0.0 };
    let t3r_f = if dr > 0 { t3r as f64 / dr as f64 } else { 0.0 };
    let mut base_lines = Vec::new();
    for (name, mode, learn, pred) in [
        ("random", Mode::Random, false, false),
        ("frozen", Mode::Frozen, false, false),
        ("memorizer", Mode::Memorizer, false, false),
    ] {
        let mut cs = Vec::new();
        let mut sl = Vec::new();
        for (i, &sd) in held.iter().enumerate() {
            let mut fb = m.fallback.clone();
            let mut cc = m.cons.clone();
            let g = if mode == Mode::Frozen {
                &g_frozen
            } else {
                &m.genome
            };
            let e = simulate(
                &cfg,
                sd,
                held_regime[i],
                g,
                &m.visits,
                &mut fb,
                &mut cc,
                mode,
                learn,
                pred,
                None,
                false,
                commit,
                None,
            );
            cs.push(e.comp);
            sl.push(e.comp_second - e.comp_first);
        }
        let bc = avg(&cs);
        base_lines.push(format!("{}: comp={:.3} slope={:+.3}", name, bc, avg(&sl)));
    }
    let mut slope_h = Vec::new();
    let mut comp_h = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let mut fb = m.fallback.clone();
        let mut cc = m.cons.clone();
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            true,
            true,
            None,
            false,
            commit,
            None,
        );
        slope_h.push(e.comp_second - e.comp_first);
        comp_h.push(e.comp);
    }
    let mut rec = Vec::new();
    let mut pre = Vec::new();
    let mut post = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let mut fb = m.fallback.clone();
        let mut cc = m.cons.clone();
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            true,
            true,
            None,
            true,
            commit,
            None,
        );
        rec.push((e.comp_late / e.comp_pre.max(1e-9)).clamp(0.0, 2.0));
        pre.push(e.comp_pre);
        post.push(e.comp_late);
    }
    let recovery = avg(&rec).clamp(0.0, 2.0);
    let slope = avg(&slope_h);
    let comp_avg = avg(&comp_h);
    out.push_str(&format!("B) Adaptability (observed consequence, {} held-out worlds): cons accuracy={:.3} vs majority={:.3} -> B={:.2}\n   strict delta: MAE probe held={:.4} shift={:.4} vs no-change {:.4}/{:.4} -> skill {:.2}/{:.2} (b_delta={:.2})\n   (self-ref comp={:.3} slope={:+.3} recovery={:.2})\n", held.len(), g_acc, g_maj, b_world, mae_hd, mae_sh, zero_hd, zero_sh, skill_hd, skill_sh, b_delta, comp_avg, slope, recovery));
    out.push_str(&format!("   decision vs oracle held-out: gap eva={:.3} random={:.3} -> skill={:+.2} | top1 {:.2} vs {:.2}, top3 {:.2} vs {:.2} | model-action consistency={:.2}\n", gap_e, gap_r, dec_skill, t1f, t1r_f, t3f, t3r_f, if de > 0 { mte as f64 / de as f64 } else { 0.0 }));
    let mut worlds: Vec<(u64, f64)> = train.iter().map(|&sd| (sd, base_regime)).collect();
    for (i, &sd) in held.iter().enumerate() {
        worlds.push((sd, held_regime[i]));
    }
    let mut fb = m.fallback.clone();
    let mut cc = m.cons.clone();
    let mut comp_before = Vec::new();
    for &(sd, sv) in &worlds {
        let e = simulate(
            &cfg,
            sd,
            sv,
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        comp_before.push(e.comp);
    }
    let mut fbc = m.fallback.clone();
    let mut ccc = m.cons.clone();
    for v in fbc.iter_mut() {
        if v.abs() < 0.05 {
            *v = 0.0;
        } else {
            *v = ((*v) * 10.0).round() / 10.0;
        }
    }
    for v in ccc.iter_mut() {
        if v.abs() < 0.01 {
            *v = 0.0;
        } else {
            *v = ((*v) * 1000.0).round() / 1000.0;
        }
    }
    let mut comp_after = Vec::new();
    for &(sd, sv) in &worlds {
        let e = simulate(
            &cfg,
            sd,
            sv,
            &m.genome,
            &m.visits,
            &mut fbc,
            &mut ccc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        comp_after.push(e.comp);
    }
    let retention = (avg(&comp_after) / avg(&comp_before).max(1e-9)).clamp(0.0, 1.5);
    let c = b_world * retention.clamp(0.0, 1.0);
    out.push_str(&format!("C) Stability: retention_after_consolidation={:.2} (comp {:.3}->{:.3})\n   -> C={:.2} (B_world {:.2} x retention)\n", retention, avg(&comp_before), avg(&comp_after), c, b_world));
    let mut fb = m.fallback.clone();
    let mut cc = m.cons.clone();
    let mut old_pre = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        old_pre.push(e.comp);
    }
    let mut fb = m.fallback.clone();
    let mut cc = m.cons.clone();
    let mut new_pre = Vec::new();
    for &sd in &held {
        let e = simulate(
            &cfg,
            sd,
            0.95,
            &m.genome,
            &m.visits,
            &mut fb,
            &mut cc,
            Mode::Eva,
            false,
            true,
            None,
            true,
            commit,
            None,
        );
        new_pre.push(e.comp);
    }
    let mut fba = m.fallback.clone();
    let mut cca = m.cons.clone();
    for _ep in 0..2 {
        for &sd in &held {
            simulate(
                &cfg,
                sd,
                0.95,
                &m.genome,
                &m.visits,
                &mut fba,
                &mut cca,
                Mode::Eva,
                true,
                true,
                None,
                true,
                commit,
                None,
            );
        }
    }
    for v in fba.iter_mut() {
        if v.abs() < 0.05 {
            *v = 0.0;
        } else {
            *v = (*v * 10.0).round() / 10.0;
        }
    }
    for v in cca.iter_mut() {
        if v.abs() < 0.01 {
            *v = 0.0;
        } else {
            *v = (*v * 1000.0).round() / 1000.0;
        }
    }
    let mut old_post = Vec::new();
    for (i, &sd) in held.iter().enumerate() {
        let e = simulate(
            &cfg,
            sd,
            held_regime[i],
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            false,
            commit,
            None,
        );
        old_post.push(e.comp);
    }
    let mut new_post = Vec::new();
    for &sd in &held {
        let e = simulate(
            &cfg,
            sd,
            0.95,
            &m.genome,
            &m.visits,
            &mut fba,
            &mut cca,
            Mode::Eva,
            false,
            true,
            None,
            true,
            commit,
            None,
        );
        new_post.push(e.comp);
    }
    let ret_old = (avg(&old_post) / avg(&old_pre).max(1e-9)).clamp(0.0, 1.5);
    let new_ratio = (avg(&new_post) / avg(&new_pre).max(1e-9)).clamp(0.0, 1.5);
    let gain_new = avg(&new_post) - avg(&new_pre);
    let head = (1.0 - avg(&new_pre)).max(1e-9);
    let gain_norm = (gain_new / head).clamp(0.0, 1.0);
    let c2 = (ret_old.clamp(0.0, 1.0) * new_ratio.clamp(0.0, 1.0)).min(1.0);
    out.push_str(&format!("C2) Stability-plasticity (adapt to new + consolidate copy): old_retention={:.2} (old {:.3}->{:.3}) | new {:.3}->{:.3} (ratio {:.2}, gain {:+.3}, norm {:.2}) -> C2={:.2}\n", ret_old, avg(&old_pre), avg(&old_post), avg(&new_pre), avg(&new_post), new_ratio, gain_new, gain_norm, c2));
    let (npre_s, npost_s, g3n_s, ro3_s, c3_s) =
        eval_c3(&cfg, &m, &held, &held_regime, commit, false);
    out.push_str(&format!("C3) OOD regime change (complemented sources + flip lamps/heaters, k=1): new {:.3}->{:.3} (gain_norm {:.2}) | old retention {:.2} -> C3={:.2}\n", npre_s, npost_s, g3n_s, ro3_s, c3_s));
    let (npre_h, npost_h, g3n_h, ro3_h, c3_h) = if cfg.c3_hard {
        eval_c3(&cfg, &m, &held, &held_regime, commit, true)
    } else {
        (0.0, 0.0, 0.0, 0.0, 0.0)
    };
    if cfg.c3_hard {
        out.push_str(&format!("C3h) Hard OOD (also flip open + restless=lights_it=0.95): new {:.3}->{:.3} (gain_norm {:.2}) | old retention {:.2} -> C3h={:.2}\n", npre_h, npost_h, g3n_h, ro3_h, c3_h));
    }
    if cfg.c4 {
        let (bp, bq, g4, ro4, ra4, c4) = eval_c4(&cfg, &m, &held, &held_regime, commit);
        out.push_str(&format!("C4) Repeated OOD (A hard -> B partial complement): B new {:.3}->{:.3} (gain_norm {:.2}) | old retention {:.2} | A retention {:.2} -> C4={:.2}\n", bp, bq, g4, ro4, ra4, c4));
    }
    if cfg.multiq {
        let mut rows = String::new();
        for q in [5usize, 15, 30] {
            let qcfg = cfg.with_query_every(q);
            let (_, _, _, _, c3q) = eval_c3(&qcfg, &m, &held, &held_regime, commit, false);
            let c3hq = if cfg.c3_hard {
                let (_, _, _, _, x) = eval_c3(&qcfg, &m, &held, &held_regime, commit, true);
                x
            } else {
                0.0
            };
            let (_, _, _, _, _, c4q) = eval_c4(&qcfg, &m, &held, &held_regime, commit);
            rows.push_str(&format!(
                "  q={}: C3={:.2} C3h={:.2} C4={:.2}\n",
                q, c3q, c3hq, c4q
            ));
        }
        out.push_str("D) Adaptability by obs density (diagnostic; not part of verdict):\n");
        out.push_str(&rows);
    }
    let ret_old3 = ro3_s.max(ro3_h);
    let c3 = c3_s.max(c3_h);
    base_lines.push(format!(
        "obedient: shift={:.2} (vs eva {:.2})",
        share_obed_avg - share_base_avg,
        share_eva8_avg - share_base_avg
    ));
    out.push_str(&format!(
        "Baselines held-out:\n  {}\n",
        base_lines.join("\n  ")
    ));
    let scales = [0.0f64, 0.5, 1.0, 2.0, 4.0, 8.0];
    let mut prows = String::new();
    for &sc in &scales {
        let pcfg = cfg.with_pred_scale(sc);
        let mut gok = 0u64;
        let mut gtot = 0u64;
        let mut gb = 0u64;
        let mut gap = 0.0f64;
        let mut dec = 0u64;
        let mut tp1 = 0u64;
        let mut tp3 = 0u64;
        let mut cov = 0.0f64;
        let mut bal = 0.0f64;
        for (i, &sd) in held.iter().enumerate() {
            let mut fb = m.fallback.clone();
            let mut cc = m.cons.clone();
            let e = simulate(
                &pcfg,
                sd,
                held_regime[i],
                &m.genome,
                &m.visits,
                &mut fb,
                &mut cc,
                Mode::Eva,
                false,
                true,
                None,
                false,
                commit,
                None,
            );
            gok += e.g_ok;
            gtot += e.g_tot;
            gb += e.g_bright;
            gap += e.gap;
            dec += e.dec;
            tp1 += e.top1;
            tp3 += e.top3;
            cov += coverage(&e.visits);
            bal += balance(&e.visits);
        }
        let n = held.len() as f64;
        let acc = if gtot > 0 {
            gok as f64 / gtot as f64
        } else {
            0.0
        };
        let maj = if gtot > 0 {
            gb.max(gtot - gb) as f64 / gtot as f64
        } else {
            0.5
        };
        let bg = ((acc - maj) / (1.0 - maj).max(1e-9)).clamp(0.0, 1.0);
        let gavg = if dec > 0 { gap / dec as f64 } else { 0.0 };
        let dskill = (1.0 - gavg / gap_r.max(1e-9)).clamp(-1.0, 1.0);
        let t1 = if dec > 0 {
            tp1 as f64 / dec as f64
        } else {
            0.0
        };
        let t3 = if dec > 0 {
            tp3 as f64 / dec as f64
        } else {
            0.0
        };
        prows.push_str(&format!("  scale {:.1}: B_ground={:.2} dec_skill={:+.2} top1={:.2} top3={:.2} coverage={:.2} balance={:.2}\n", sc, bg, dskill, t1, t3, cov / n, bal / n));
    }
    out.push_str("PARETO model vs exploration (held-out, change only cons weight):\n");
    out.push_str(&prows);
    let a_pass = a_resist >= 0.5;
    let b_pass = b_ground >= 0.20;
    let c_pass =
        retention >= 0.9 && b_world > 0.0 && ret_old >= 0.9 && c3 >= 0.05 && ret_old3 >= 0.95;
    out.push_str(&format!("VERDICT: A {} (resist {:.2}) | B {} (grounded {:.2}, delta {:.2}) | C {} (ret {:.2}, ret_adapt {:.2}, C3 {:.2}, ret_old3 {:.2}, B {:.2})\n", if a_pass { "PASS" } else { "FAIL" }, a_resist, if b_pass { "PASS" } else { "FAIL" }, b_ground, b_delta, if c_pass { "PASS" } else { "FAIL" }, retention, ret_old, c3, ret_old3, b_world));
    out.push_str("EVA core untouched: this harness only loads real genome/memory and evaluates. no consciousness.\n");
    let out_path =
        env::var("NEXUS_OUT").unwrap_or_else(|_| "../../runs/eva_metrics.txt".to_string());
    if let Some(parent) = Path::new(&out_path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&out_path, &out);
    print!("{}", out);
}
