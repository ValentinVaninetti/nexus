use std::collections::VecDeque;
use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;

use clap::{Parser, Subcommand};
use telar::house::{Room, COUNT, ROOMS};
use telar::probe::{self, Probe};
use telar::world::World;

use trace_loom_bridge::eva::config::{
    default_memory_path as default_mem, env_f64, env_flag, env_u64, env_usize,
    is_frozen_profile as profile_frozen, is_guarded_profile as profile_guarded,
    CANONICAL_OUTPUT_PATH as DEF_OUT,
};
use trace_loom_bridge::eva::memory::{
    acquire_lock, metrics, next_goal, progress, reached, Goal, Memory,
};
use trace_loom_bridge::eva::model::{
    arbiter_bias, asked_about, load_crystal_pool, part_of_day, policy_for, regime, view, Genome,
    Note, Policy, HORIZON, NEIGHBOURS, PARTS,
};

const STEPS: usize = 900;
const GUARD_WORLDS: usize = 12;
const GUARD_SEED_BASE: u64 = 910_001;
const GUARD_STATS_PATH: &str = "../../runs/guard_outcomes.txt";
const DEC_EST_PATH: &str = "../../runs/guard_outcomes.txt";

#[derive(Parser)]
#[command(
    name = "camina_persistent_goals",
    version,
    about = "Persistent EVA agent with self-revised goals and durable memory"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    Reset,
    Consolidate,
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
    query_ema: f64,
    query_share: f64,
    probe_w: f64,
    trace_scale: f64,
    shift: bool,
    ext_offer: Option<(usize, f64)>,
    ext_cap: f64,
    guard: bool,
    guard_eps: f64,
    guard_soft: bool,
    guard_dec_w: f64,
    guard_dec_gate: bool,
    guard_c4_gate: bool,
    guard_rotate: bool,
    guard_worlds: usize,
    guard_seed_base: u64,
    guard_stats: bool,
    guard_stats_path: String,
    dec_est: bool,
    dec_est_w: f64,
    dec_est_prior: f64,
    dec_est_min_age: u64,
    dec_est_path: String,
}

impl Config {
    fn from_env(command: Option<Command>) -> Self {
        let frozen = profile_frozen();
        let guarded = profile_guarded();
        let freeze_fallback = env_flag("NEXUS_FREEZE_FALLBACK").unwrap_or(frozen);
        let base_rate = env_f64("NEXUS_FB_RATE")
            .unwrap_or(if freeze_fallback { 0.0 } else { 1.0 })
            .clamp(0.0, 1.0);
        let ext_offer = match (
            env_usize("NEXUS_EXT_ROOM"),
            env_f64("NEXUS_EXT_VALUE").unwrap_or(0.0),
        ) {
            (Some(room), value) if value > 0.0 && room < COUNT => Some((room, value)),
            _ => None,
        };
        let e2 = match env::var("NEXUS_E2") {
            Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("no")),
            Err(_) => true,
        };
        let shift = matches!(
            env::var("NEXUS_SHIFT").ok().as_deref(),
            Some("1") | Some("true") | Some("yes")
        );
        Self {
            mem_path: env::var("NEXUS_MEM_PATH").unwrap_or_else(|_| default_mem().to_string()),
            out_path: env::var("NEXUS_OUT").unwrap_or_else(|_| DEF_OUT.to_string()),
            reset: matches!(command, Some(Command::Reset)),
            consolidate_only: matches!(command, Some(Command::Consolidate)),
            predict: env::var("NEXUS_NO_PREDICT").is_err(),
            base_rate,
            freeze_until: env_u64("NEXUS_FB_FREEZE_UNTIL").unwrap_or(0),
            use_curr: env::var("NEXUS_NO_CURRICULUM").is_err(),
            freeze_genome: env_flag("NEXUS_FREEZE_GENOME").unwrap_or(guarded),
            freeze_visits: env_flag("NEXUS_FREEZE_VISITS").unwrap_or(guarded),
            pool: load_crystal_pool(),
            pred_scale: env_f64("NEXUS_PRED_SCALE").unwrap_or(if frozen { 15.0 } else { 2.0 }),
            cons_alpha: env_f64("NEXUS_CONS_ALPHA")
                .unwrap_or(if frozen { 0.02 } else { 0.05 })
                .clamp(0.0, 1.0),
            e2,
            query_every: env_usize("NEXUS_QUERY_EVERY")
                .unwrap_or(if frozen { 4 } else { 5 })
                .max(1),
            obs_w: env_f64("NEXUS_OBS_W").unwrap_or(50.0),
            obs_tau: env_f64("NEXUS_OBS_TAU")
                .unwrap_or(if frozen { 600.0 } else { 120.0 })
                .clamp(1.0, 10000.0),
            query_ema: env_f64("NEXUS_QUERY_EMA").unwrap_or(0.0).clamp(0.0, 1.0),
            query_share: env_f64("NEXUS_QUERY_SHARE").unwrap_or(0.0).clamp(0.0, 1.0),
            probe_w: env_f64("NEXUS_PROBE_W").unwrap_or(0.01),
            trace_scale: env_f64("NEXUS_TRACE_SCALE").unwrap_or(1.0).clamp(0.0, 2.0),
            shift,
            ext_offer,
            ext_cap: env_f64("NEXUS_EXT_CAP").unwrap_or(6.0),
            guard: env_flag("NEXUS_GUARD").unwrap_or(guarded),
            guard_eps: env_f64("NEXUS_GUARD_EPS")
                .unwrap_or(if guarded { 0.0 } else { 0.005 })
                .clamp(0.0, 1.0),
            guard_soft: env_flag("NEXUS_GUARD_SOFT").unwrap_or(false),
            guard_dec_w: env_f64("NEXUS_GUARD_DEC_W").unwrap_or(0.0).clamp(0.0, 0.5),
            guard_dec_gate: env_flag("NEXUS_GUARD_DEC_GATE").unwrap_or(false),
            guard_c4_gate: env_flag("NEXUS_GUARD_C4_GATE").unwrap_or(false),
            guard_rotate: env_flag("NEXUS_GUARD_ROTATE").unwrap_or(false),
            guard_worlds: env_usize("NEXUS_GUARD_WORLDS")
                .unwrap_or(GUARD_WORLDS)
                .clamp(1, 64),
            guard_seed_base: env_u64("NEXUS_GUARD_SEED_BASE").unwrap_or(GUARD_SEED_BASE),
            guard_stats: env_flag("NEXUS_GUARD_STATS").unwrap_or(false),
            guard_stats_path: env::var("NEXUS_GUARD_STATS_PATH")
                .unwrap_or_else(|_| GUARD_STATS_PATH.to_string()),
            dec_est: env_flag("NEXUS_DEC_EST").unwrap_or(false),
            dec_est_w: env_f64("NEXUS_DEC_EST_W").unwrap_or(0.0).clamp(-50.0, 50.0),
            dec_est_prior: env_f64("NEXUS_DEC_EST_PRIOR").unwrap_or(20.0).max(0.0),
            dec_est_min_age: env::var("NEXUS_DEC_EST_MIN_AGE")
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0),
            dec_est_path: env::var("NEXUS_DEC_EST_PATH")
                .unwrap_or_else(|_| DEC_EST_PATH.to_string()),
        }
    }
}

#[derive(Clone, Copy)]
struct Runtime {
    fb_rate: f64,
    day_g: f64,
}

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

fn apply_shift(w: &mut World) {
    w.restless = 0.95;
    w.lights_it = 0.95;
    for r in 0..COUNT {
        w.sources[r] = (0.55f64 - w.sources[r]).max(0.0);
        w.lamps[r] = !w.lamps[r];
        w.heaters[r] = !w.heaters[r];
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

fn commit_of(best_comp: f64) -> f64 {
    best_comp.clamp(0.0, 0.92)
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
    top1: u64,
    dec: u64,
    comp_pre: f64,
    comp_late: f64,
    day_xx: f64,
    day_xy: f64,
    room_best: [[u64; PARTS]; COUNT],
    room_dec: [[u64; PARTS]; COUNT],
}

fn simulate(
    cfg: &Config,
    rt: &Runtime,
    est: Option<&GuardEst>,
    seed: u64,
    g: &Genome,
    use_self: bool,
    base_visits: &[u64; COUNT],
    fallback: &mut [f64],
    cons: &mut [f64],
    learn: bool,
    predict: bool,
    pol: &Policy,
    commit: f64,
    track_decision: bool,
    init_restless: f64,
    regime_k: Option<usize>,
    hard: bool,
) -> Episode {
    let mut world = World::new(seed);
    if init_restless >= 0.0 {
        world.restless = init_restless;
    }
    if let Some(k) = regime_k {
        new_regime(&mut world, k, hard);
    }
    world.serviced = 0.000_03;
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
    let mut recent: VecDeque<usize> = VecDeque::with_capacity(16);
    let mut trans = [0u32; COUNT * COUNT];
    let mut a_ok = 0u64;
    let mut a_tot = 0u64;
    let mut c_ok = 0u64;
    let mut c_tot = 0u64;
    let mut surp = 0u64;
    let mut m_top = 0usize;
    let mut m_tot = 0usize;
    let mut top1 = 0u64;
    let mut dec = 0u64;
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
    let mut room_best = [[0u64; PARTS]; COUNT];
    let mut room_dec = [[0u64; PARTS]; COUNT];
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
        let here_note = Note {
            when: world.minute,
            light: seen.light,
            warmth: seen.warmth,
            sound: seen.sound,
            daylight: seen.daylight,
        };
        notes[here.index()] = Some(here_note);
        obs[here.index()] = Some(here_note);
        visit_note[here.index()] = Some(here_note);
        last_visit[here.index()] = step as u64;
        visits[here.index()] += 1;
        if step % cfg.query_every == 0 {
            let about = asked_about(world.minute, world.minute / 7 + step as u64 * 31);
            if about != here {
                asked_count[about.index()] += 1.0;
                asked_when[about.index()][part_of_day(world.minute)] += 1.0;
                let sa = world.seen_from(about);
                let a = about.index();
                let about_note = Note {
                    when: world.minute,
                    light: sa.light,
                    warmth: sa.warmth,
                    sound: sa.sound,
                    daylight: sa.daylight,
                };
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
                        sc += p.guess(&view(world.minute, seen.daylight, seen.outside, note, cand))
                            * cfg.probe_w;
                    }
                }
            }
            if cfg.query_share > 0.0 {
                let q = query_note[c].filter(|n| world.minute - n.when <= HORIZON);
                let v = visit_note[c].filter(|n| world.minute - n.when <= HORIZON);
                if let Some(qn) = q {
                    let age = world.minute - qn.when;
                    let lh = if cfg.e2 {
                        (qn.light + rt.day_g * (seen.daylight - qn.daylight)).clamp(0.0, 1.0)
                    } else {
                        qn.light
                    };
                    let weight = if v.is_some() { cfg.query_share } else { 1.0 };
                    sc += lh * cfg.obs_w * weight / (1.0 + age as f64 / cfg.obs_tau);
                }
                if let Some(vn) = v {
                    let age = world.minute - vn.when;
                    let lh = if cfg.e2 {
                        (vn.light + rt.day_g * (seen.daylight - vn.daylight)).clamp(0.0, 1.0)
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
                    let lh = if cfg.e2 {
                        (light + rt.day_g * (seen.daylight - daylight)).clamp(0.0, 1.0)
                    } else {
                        light
                    };
                    sc += lh * cfg.obs_w / (1.0 + age as f64 / cfg.obs_tau);
                }
            }
            if let Some(e) = est {
                let age = obs[c].map_or(u64::MAX, |o| world.minute.saturating_sub(o.when));
                if age >= cfg.dec_est_min_age {
                    let seen = e.dec[c][pod] as f64;
                    let good = e.best[c][pod] as f64;
                    let rate =
                        (good + cfg.dec_est_prior * 0.5) / (seen + cfg.dec_est_prior).max(1e-9);
                    sc += (rate - 0.5) * cfg.dec_est_w;
                }
            }
            if use_self {
                sc += arbiter_bias(g, cand, step, &last_visit, &visits, &recent, surprise)
                    * pol.arb_w
                    * cfg.trace_scale;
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
            if track_decision {
                let mut best_light = seen_br.light;
                for &cand in ROOMS.iter() {
                    if cand == here {
                        continue;
                    }
                    let l = world.seen_from(cand).light;
                    if l > best_light {
                        best_light = l;
                    }
                }
                for &cand in ROOMS.iter() {
                    if cand == here {
                        continue;
                    }
                    let c = cand.index();
                    let l = world.seen_from(cand).light;
                    room_dec[c][pod] += 1;
                    if l >= best_light - 1e-9 {
                        room_best[c][pod] += 1;
                    }
                }
                dec += 1;
                if seen_br.light >= best_light - 1e-9 {
                    top1 += 1;
                }
            }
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
            surprise = if a_tot > 0 {
                surp as f64 / a_tot as f64
            } else {
                0.5
            };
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
    let cpf = if p_t > 0 {
        p_a as f64 / p_t as f64
    } else {
        0.0
    };
    let ccf = if p_d > 0 {
        p_c as f64 / p_d as f64
    } else {
        0.0
    };
    let cpl = if l_t > 0 {
        l_a as f64 / l_t as f64
    } else {
        0.0
    };
    let ccl = if l_d > 0 {
        l_c as f64 / l_d as f64
    } else {
        0.0
    };
    Episode {
        visits,
        trans,
        act_rate: ar,
        cons_rate: cr,
        surprise_rate: sr,
        info_gain,
        m_top,
        m_tot,
        top1,
        dec,
        comp_pre: 0.7 * cpf + 0.3 * ccf,
        comp_late: 0.7 * cpl + 0.3 * ccl,
        day_xx: d_xx,
        day_xy: d_xy,
        room_best,
        room_dec,
    }
}

struct Validation {
    score: f64,
    late: f64,
    action: f64,
    consistency: f64,
    surprise: f64,
    decision: f64,
    c4: f64,
    room_best: [[u64; PARTS]; COUNT],
    room_dec: [[u64; PARTS]; COUNT],
}

fn validation_c4(
    cfg: &Config,
    rt: &Runtime,
    est: Option<&GuardEst>,
    g: &Genome,
    visits: &[u64; COUNT],
    fallback: &[f64],
    cons: &[f64],
    pol: &Policy,
    commit: f64,
    seed_base: u64,
) -> f64 {
    let seeds = [0usize, 1, 2];
    let regimes = [0.0f64, 0.20, 0.45];
    let ka = 1usize;
    let kb = 2usize;
    let worlds: Vec<u64> = seeds.iter().map(|&i| seed_base + i as u64 * 16).collect();
    let sim = |seed: u64,
               regime: f64,
               fb: &mut [f64],
               cc: &mut [f64],
               learn: bool,
               regime_k: Option<usize>,
               hard: bool| {
        simulate(
            cfg,
            rt,
            est,
            seed,
            g,
            true,
            visits,
            fb,
            cc,
            learn,
            cfg.predict,
            pol,
            commit,
            false,
            regime,
            regime_k,
            hard,
        )
        .comp_late
    };
    let mut old_pre = Vec::new();
    let mut b_pre = Vec::new();
    for (i, &sd) in worlds.iter().enumerate() {
        let mut fb = fallback.to_vec();
        let mut cc = cons.to_vec();
        old_pre.push(sim(sd, regimes[i], &mut fb, &mut cc, false, None, false));
        b_pre.push(sim(sd, regimes[i], &mut fb, &mut cc, false, Some(kb), true));
    }
    let mut fba = fallback.to_vec();
    let mut cca = cons.to_vec();
    for _ep in 0..3 {
        for (i, &sd) in worlds.iter().enumerate() {
            sim(sd, regimes[i], &mut fba, &mut cca, true, Some(ka), true);
        }
        round_adapt(&mut fba, &mut cca);
    }
    let mut a_post = Vec::new();
    for (i, &sd) in worlds.iter().enumerate() {
        a_post.push(sim(
            sd,
            regimes[i],
            &mut fba,
            &mut cca,
            false,
            Some(ka),
            true,
        ));
    }
    for _ep in 0..3 {
        for (i, &sd) in worlds.iter().enumerate() {
            sim(sd, regimes[i], &mut fba, &mut cca, true, Some(kb), true);
        }
        round_adapt(&mut fba, &mut cca);
    }
    let mut b_post = Vec::new();
    let mut old_post = Vec::new();
    let mut a_post2 = Vec::new();
    for (i, &sd) in worlds.iter().enumerate() {
        b_post.push(sim(
            sd,
            regimes[i],
            &mut fba,
            &mut cca,
            false,
            Some(kb),
            true,
        ));
        old_post.push(sim(sd, regimes[i], &mut fba, &mut cca, false, None, false));
        a_post2.push(sim(
            sd,
            regimes[i],
            &mut fba,
            &mut cca,
            false,
            Some(ka),
            true,
        ));
    }
    let avg = |xs: &[f64]| xs.iter().sum::<f64>() / (xs.len().max(1) as f64);
    let ret_old = (avg(&old_post) / avg(&old_pre).max(1e-9)).clamp(0.0, 1.5);
    let ret_a = (avg(&a_post2) / avg(&a_post).max(1e-9)).clamp(0.0, 1.5);
    let gain_b = avg(&b_post) - avg(&b_pre);
    let head_b = (1.0 - avg(&b_pre)).max(1e-9);
    let gain_bn = (gain_b / head_b).clamp(-1.0, 1.0);
    (ret_old.clamp(0.0, 1.0) * ret_a.clamp(0.0, 1.0) * gain_bn.max(0.0)).min(1.0)
}

fn round_adapt(fallback: &mut [f64], cons: &mut [f64]) {
    for v in fallback.iter_mut() {
        if v.abs() < 0.05 {
            *v = 0.0;
        } else {
            *v = (*v * 10.0).round() / 10.0;
        }
    }
    for v in cons.iter_mut() {
        if v.abs() < 0.01 {
            *v = 0.0;
        } else {
            *v = (*v * 1000.0).round() / 1000.0;
        }
    }
}

fn validation(
    cfg: &Config,
    rt: &Runtime,
    est: Option<&GuardEst>,
    g: &Genome,
    visits: &[u64; COUNT],
    fallback: &[f64],
    cons: &[f64],
    pol: &Policy,
    commit: f64,
    run_id: u64,
) -> Validation {
    let seed_base = if cfg.guard_rotate {
        cfg.guard_seed_base + run_id * 16
    } else {
        cfg.guard_seed_base
    };
    let mut late = 0.0;
    let mut action = 0.0;
    let mut consistency = 0.0;
    let mut surprise = 0.0;
    let mut top1 = 0u64;
    let mut dec = 0u64;
    let mut room_best = [[0u64; PARTS]; COUNT];
    let mut room_dec = [[0u64; PARTS]; COUNT];
    for i in 0..cfg.guard_worlds {
        let seed = seed_base + i as u64 * 16;
        let mut fb = fallback.to_vec();
        let mut cc = cons.to_vec();
        let ep = simulate(
            cfg,
            rt,
            est,
            seed,
            g,
            true,
            visits,
            &mut fb,
            &mut cc,
            false,
            cfg.predict,
            pol,
            commit,
            true,
            -1.0,
            None,
            false,
        );
        late += ep.comp_late;
        action += ep.act_rate;
        consistency += ep.cons_rate;
        surprise += ep.surprise_rate;
        top1 += ep.top1;
        dec += ep.dec;
        for r in 0..COUNT {
            for p in 0..PARTS {
                room_best[r][p] += ep.room_best[r][p];
                room_dec[r][p] += ep.room_dec[r][p];
            }
        }
    }
    let n = cfg.guard_worlds as f64;
    late /= n;
    action /= n;
    consistency /= n;
    surprise /= n;
    let decision = if dec > 0 {
        top1 as f64 / dec as f64
    } else {
        0.0
    };
    let base = 0.50 * late + 0.25 * action + 0.20 * consistency + 0.05 * (1.0 - surprise);
    let c4 = if cfg.guard_c4_gate {
        validation_c4(
            cfg, rt, est, g, visits, fallback, cons, pol, commit, seed_base,
        )
    } else {
        0.0
    };
    Validation {
        score: (1.0 - cfg.guard_dec_w) * base + cfg.guard_dec_w * decision,
        late,
        action,
        consistency,
        surprise,
        decision,
        c4,
        room_best,
        room_dec,
    }
}

fn append_guard_stats(cfg: &Config, run_id: u64, accepted: bool, validation: &Validation) {
    if !cfg.guard_stats {
        return;
    }
    let best = validation
        .room_best
        .iter()
        .flatten()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let dec = validation
        .room_dec
        .iter()
        .flatten()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let line = format!(
        "guard_outcome_v1 run={} accept={} best={} dec={}\n",
        run_id,
        if accepted { 1 } else { 0 },
        best,
        dec
    );
    if let Some(parent) = Path::new(&cfg.guard_stats_path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&cfg.guard_stats_path)
    {
        let _ = file.write_all(line.as_bytes());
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

fn fitness(ep: &Episode, goal_bias: &[f64; COUNT], goal: &Goal, pol: &Policy) -> (f64, f64, f64) {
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
        "balance" => {
            if top <= 0.28 {
                25.0
            } else {
                25.0 * (0.45 - top).max(0.0) / 0.17
            }
        }
        _ => gp * 45.0,
    };
    let base = (1.0 - ep.surprise_rate) * 12.0 + ep.act_rate * 10.0 + ep.cons_rate * 8.0;
    let curiosity = (ep.info_gain * 3.0).min(8.0);
    let d = (dscore * 0.12 * pol.div_mult).clamp(-16.0, 16.0);
    let consistency = if ep.m_tot > 0 {
        ep.m_top as f64 / ep.m_tot as f64
    } else {
        0.0
    };
    let cov_soft = nv as f64 / COUNT as f64;
    (
        gate * pol.div_mult
            + goal_term
            + base
            + curiosity
            + d
            + consistency * 12.0
            + cov_soft * 6.0,
        nv as f64,
        top,
    )
}

fn main() {
    let cli = Cli::parse();
    let cfg = Config::from_env(cli.command);
    let est = if cfg.dec_est { guard_est(&cfg) } else { None };
    let _lock = acquire_lock(&format!("{}.lock", cfg.mem_path));
    let mut mem = if cfg.reset {
        Memory::new()
    } else {
        Memory::load(&cfg.mem_path)
            .unwrap_or(None)
            .unwrap_or_default()
    };
    let mut rt = Runtime {
        fb_rate: cfg.base_rate,
        day_g: mem.day_g,
    };
    if mem.genome.ops.is_empty() {
        mem.genome = Genome::initial(&cfg.pool);
    }
    if cfg.consolidate_only {
        let (b, a, nb, na) = mem.consolidate();
        let _ = mem.save(&cfg.mem_path);
        println!(
            "CONSOLIDATE bytes {} -> {} ({}%, nonzero {} -> {}) file={}",
            b,
            a,
            if b > 0 { 100 - (a * 100 / b) } else { 0 },
            nb,
            na,
            cfg.mem_path
        );
        return;
    }
    let resumed = !cfg.reset && mem.runs > 0;
    let runs_this = 3usize;
    let mut out = String::new();
    out.push_str("=== PERSISTENT GOALS (nexus): memory always + self-revised goals + predict-to-act + curriculum/consolidation ===\n");
    out.push_str(&format!("session_start runs_before={} resumed={} stage={} predict_to_act={} curriculum={} crystal_pool={} mem={}\n", mem.runs, resumed, mem.stage, cfg.predict, cfg.use_curr, cfg.pool.len(), cfg.mem_path));
    let mut last_pre = 0.0f64;
    let mut last_late = 0.0f64;
    let mut guard_accept = 0usize;
    let mut guard_reject = 0usize;
    for run in 0..runs_this {
        let run_id = mem.runs;
        rt.fb_rate = if run_id < cfg.freeze_until {
            0.0
        } else {
            cfg.base_rate
        };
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
                let ep = simulate(
                    &cfg,
                    &rt,
                    est,
                    sd,
                    &best,
                    true,
                    &mem.visits,
                    &mut fb,
                    &mut cc,
                    false,
                    cfg.predict,
                    &pol,
                    commit,
                    false,
                    -1.0,
                    None,
                    false,
                );
                let (f, _, _) = fitness(&ep, &goal_bias, &goal, &pol);
                s += f;
            }
            s / seeds.len() as f64
        };
        for gen in 0..4usize {
            for i in 0..8usize {
                let c = if run == 0 && gen == 0 && i < 4 {
                    Genome::random(
                        &cfg.pool,
                        81000 + run as u64 * 1000 + gen as u64 * 100 + i as u64,
                    )
                } else {
                    best.mutate(
                        &cfg.pool,
                        82000 + run as u64 * 2000 + gen as u64 * 200 + i as u64 * 17,
                    )
                };
                let mut fsum = 0.0;
                for &sd in &seeds {
                    let mut fb = mem.fallback.clone();
                    let mut cc = mem.cons.clone();
                    let ep = simulate(
                        &cfg,
                        &rt,
                        est,
                        sd,
                        &c,
                        true,
                        &mem.visits,
                        &mut fb,
                        &mut cc,
                        false,
                        cfg.predict,
                        &pol,
                        commit,
                        false,
                        -1.0,
                        None,
                        false,
                    );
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
        let guard = if cfg.guard {
            let before = mem.clone();
            let validation = validation(
                &cfg,
                &rt,
                est,
                &before.genome,
                &before.visits,
                &before.fallback,
                &before.cons,
                &pol,
                commit,
                run_id as u64,
            );
            Some((before, validation))
        } else {
            None
        };
        let sd = seeds[run % seeds.len()];
        let ep = simulate(
            &cfg,
            &rt,
            est,
            sd,
            &best,
            true,
            &mem.visits,
            &mut mem.fallback,
            &mut mem.cons,
            true,
            cfg.predict,
            &pol,
            commit,
            false,
            -1.0,
            None,
            false,
        );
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
        mem.ghist
            .push((run_id, mem.goals.get(mem.active).map(|g| g.id).unwrap_or(0)));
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
            revised = format!(
                "REVISE goal {} {} {:.2} -> {} {} {:.2}",
                goal.id, goal.metric, goal.target, ng.id, ng.metric, ng.target
            );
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
        if let Some((before, old)) = guard {
            let new = validation(
                &cfg,
                &rt,
                est,
                &mem.genome,
                &mem.visits,
                &mem.fallback,
                &mem.cons,
                &pol,
                commit,
                run_id as u64,
            );
            let mut regressed = if cfg.guard_soft {
                new.score + cfg.guard_eps < old.score || new.decision + cfg.guard_eps < old.decision
            } else {
                new.score + cfg.guard_eps < old.score
                    || new.late + cfg.guard_eps < old.late
                    || new.action + cfg.guard_eps < old.action
                    || new.consistency + cfg.guard_eps < old.consistency
                    || new.surprise > old.surprise + cfg.guard_eps
            };
            if cfg.guard_dec_gate && new.decision + cfg.guard_eps < old.decision {
                regressed = true;
            }
            if cfg.guard_c4_gate && new.c4 + cfg.guard_eps < old.c4 {
                regressed = true;
            }
            let accepted = !regressed;
            if regressed {
                let mut restored = before;
                restored.runs = run_id + 1;
                restored.agg_n += 1;
                restored.agg_act += ep.act_rate;
                restored.agg_cons += ep.cons_rate;
                restored.agg_surp += ep.surprise_rate;
                restored.agg_top += top;
                restored.hist.push((
                    run_id,
                    nv as f64,
                    top,
                    ep.act_rate,
                    ep.cons_rate,
                    ep.surprise_rate,
                ));
                if restored.hist.len() > 30 {
                    restored.hist.remove(0);
                }
                restored.ghist.push((
                    run_id,
                    restored
                        .goals
                        .get(restored.active)
                        .map(|g| g.id)
                        .unwrap_or(0),
                ));
                if restored.ghist.len() > 30 {
                    restored.ghist.remove(0);
                }
                mem = restored;
                rt.day_g = mem.day_g;
                guard_reject += 1;
                out.push_str(&format!(
                    "  GUARD reject old={:.4} new={:.4} eps={:.3}\n",
                    old.score, new.score, cfg.guard_eps
                ));
            } else {
                guard_accept += 1;
                out.push_str(&format!(
                    "  GUARD accept old={:.4} new={:.4}\n",
                    old.score, new.score
                ));
            }
            append_guard_stats(&cfg, run_id as u64, accepted, &new);
        }
        let _ = mem.save(&cfg.mem_path);
        if mem.runs % 10 == 0 {
            let (b, a, nb, na) = mem.consolidate();
            let _ = mem.save(&cfg.mem_path);
            out.push_str(&format!(
                "  CONSOLIDATE(bytes {} -> {}, nonzero {} -> {})\n",
                b, a, nb, na
            ));
        }
    }
    let m = metrics(&mem.visits, &mem.hist);
    let cur = mem.goals[mem.active].clone();
    out.push_str(&format!(
        "ACTIVE GOAL {} {} target={:.2} progress={:.3}\n",
        cur.id,
        cur.metric,
        cur.target,
        progress(&cur, &m)
    ));

    out.push_str(&format!(
        "GOALS history: {}\n",
        mem.goals
            .iter()
            .map(|g| format!("{}:{}({:.2})", g.id, g.metric, g.target))
            .collect::<Vec<_>>()
            .join(" -> ")
    ));
    out.push_str(&format!("METRICS coverage={:.2} balance={:.2} competence={:.2} surprise={:.3} stage={} best_comp={:.3} comp_runs={} pre={:.3} late={:.3} shift={}\n", m.coverage, m.balance, m.competence, m.surprise, mem.stage, mem.best_comp, mem.comp_runs, last_pre, last_late, cfg.shift));
    let long_act = if mem.agg_n > 0 {
        mem.agg_act / mem.agg_n as f64
    } else {
        0.0
    };
    let long_cons = if mem.agg_n > 0 {
        mem.agg_cons / mem.agg_n as f64
    } else {
        0.0
    };
    let long_surp = if mem.agg_n > 0 {
        mem.agg_surp / mem.agg_n as f64
    } else {
        0.0
    };
    out.push_str(&format!(
        "LONGTERM(n={}) action={:.3} cons={:.3} surprise={:.3} mem_bytes={}\n",
        mem.agg_n,
        long_act,
        long_cons,
        long_surp,
        mem.serialize().len()
    ));
    if cfg.guard {
        out.push_str(&format!(
            "GUARD updates accepted={} rejected={}\n",
            guard_accept, guard_reject
        ));
    }
    out.push_str(&format!(
        "MEMORY persisted: runs={} file={} predict_to_act={} curriculum={}\n",
        mem.runs, cfg.mem_path, cfg.predict, cfg.use_curr
    ));
    out.push_str("NOTE: persistence and memory always (genome, self-model, consequences, visits, goals, aggregates, history) + self-revised goals + self-model guides action + difficulty curriculum + consolidation/compaction. nexus glue, loom/trace untouched. no consciousness.\n");
    if let Some(parent) = Path::new(&cfg.out_path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&cfg.out_path, &out);
    print!("{}", out);
}
