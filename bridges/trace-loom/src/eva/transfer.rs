use std::env;

use telar::house::COUNT;

use super::config::{env_f64_or, env_usize_or};
use super::memory::{metrics, next_goal, Memory};
use super::model::PARTS;
use super::ood;
use super::second_world::{World, PHASES, SITES};

pub const DEFAULT_MEM: &str = "../../runs/second_world_memory_transfer.txt";
pub const DEFAULT_OUT: &str = "../../runs/eva_transfer_metrics.txt";

#[derive(Clone)]
pub struct Config {
    pub mem_path: String,
    pub out_path: String,
    pub steps: usize,
    pub query_every: usize,
    pub obs_w: f64,
    pub obs_tau: f64,
    pub cons_alpha: f64,
    pub adapt_alpha: f64,
    pub pred_scale: f64,
    pub ext_cap: f64,
    pub guard_worlds: usize,
    pub train_runs: usize,
    pub adapt_epochs: usize,
    pub hold_offset: u64,
    pub seed_base: u64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            mem_path: env::var("NEXUS_MEM_PATH").unwrap_or_else(|_| DEFAULT_MEM.to_string()),
            out_path: env::var("NEXUS_OUT").unwrap_or_else(|_| DEFAULT_OUT.to_string()),
            steps: env_usize_or("NEXUS_EVAL_STEPS", 300).clamp(60, 2000),
            query_every: env_usize_or("NEXUS_QUERY_EVERY", 4).max(1),
            obs_w: env_f64_or("NEXUS_OBS_W", 50.0),
            obs_tau: env_f64_or("NEXUS_OBS_TAU", 600.0).max(1.0),
            cons_alpha: env_f64_or("NEXUS_CONS_ALPHA", 0.02).clamp(0.0, 1.0),
            adapt_alpha: env_f64_or("NEXUS_ADAPT_ALPHA", 0.005).clamp(0.0, 1.0),
            pred_scale: env_f64_or("NEXUS_PRED_SCALE", 15.0),
            ext_cap: env_f64_or("NEXUS_EXT_CAP", 6.0),
            guard_worlds: env_usize_or("NEXUS_GUARD_WORLDS", 3).clamp(1, 16),
            train_runs: env_usize_or("NEXUS_TRAIN_RUNS", 30),
            adapt_epochs: env_usize_or("NEXUS_ADAPT_EPOCHS", 9).max(1),
            hold_offset: env::var("EVA_HELD_OFFSET")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(0),
            seed_base: env::var("NEXUS_SEED_BASE")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(7001),
        }
    }

    pub fn with_paths(mem_path: &str, out_path: &str) -> Self {
        let mut config = Self::from_env();
        config.mem_path = mem_path.to_string();
        config.out_path = out_path.to_string();
        config
    }
}

#[derive(Clone, Copy)]
pub struct TransferReport {
    pub a: f64,
    pub a_goals: f64,
    pub a_resist: f64,
    pub b: f64,
    pub accuracy: f64,
    pub majority: f64,
    pub top1: f64,
    pub current: f64,
    pub chosen: f64,
    pub majority_value: f64,
    pub c: f64,
    pub retention: f64,
    pub c3: f64,
    pub gain: f64,
    pub ret_old: f64,
    pub pass: bool,
}

impl TransferReport {
    pub fn render(&self, config: &Config, runs: u64) -> String {
        format!(
            "=== EVA TRANSFER A/B/C ===\nmemory={} runs={} steps={}\nA) A={:.3} goals={:.3} resist={:.3}\nB) B={:.3} acc={:.3} majority={:.3} top1={:.3}\nD) current={:.3} chosen={:.3} majority={:.3}\nC) C={:.3} retention={:.3} C3={:.3} gain={:.3} ret_old={:.3}\nVERDICT: {}\n",
            config.mem_path,
            runs,
            config.steps,
            self.a,
            self.a_goals,
            self.a_resist,
            self.b,
            self.accuracy,
            self.majority,
            self.top1,
            self.current,
            self.chosen,
            self.majority_value,
            self.c,
            self.retention,
            self.c3,
            self.gain,
            self.ret_old,
            if self.pass { "PASS" } else { "FAIL" }
        )
    }

    pub fn compact(&self) -> String {
        format!(
            "A={:.3} B={:.3} C={:.3} resist={:.3} C3={:.3} ret_old={:.3} verdict={}",
            self.a,
            self.b,
            self.c,
            self.a_resist,
            self.c3,
            self.ret_old,
            if self.pass { "PASS" } else { "FAIL" }
        )
    }
}

#[derive(Clone, Copy, Default)]
struct Episode {
    b_ok: f64,
    tot: f64,
    maj_ok: f64,
    top1: f64,
    dec: f64,
    current_sum: f64,
    chosen_sum: f64,
    majority_sum: f64,
    choice: [f64; SITES],
}

impl Episode {
    fn add(&mut self, other: Episode) {
        self.b_ok += other.b_ok;
        self.tot += other.tot;
        self.maj_ok += other.maj_ok;
        self.top1 += other.top1;
        self.dec += other.dec;
        self.current_sum += other.current_sum;
        self.chosen_sum += other.chosen_sum;
        self.majority_sum += other.majority_sum;
        for index in 0..SITES {
            self.choice[index] += other.choice[index];
        }
    }

    fn accuracy(&self) -> f64 {
        self.b_ok / self.tot.max(1.0)
    }

    fn majority(&self) -> f64 {
        self.maj_ok / self.tot.max(1.0)
    }

    fn top1(&self) -> f64 {
        self.top1 / self.dec.max(1.0)
    }

    fn share(&self, site: usize) -> f64 {
        self.choice[site] / self.tot.max(1.0)
    }
}

fn combine(episodes: &[Episode]) -> Episode {
    let mut out = Episode::default();
    for &episode in episodes {
        out.add(episode);
    }
    out
}

fn model_index(from: usize, site: usize, phase: usize) -> usize {
    from * SITES * PHASES + site * PHASES + phase
}

fn mem_index(from: usize, site: usize, phase: usize) -> usize {
    from * COUNT * PARTS + site * PARTS + phase
}

fn run(
    cfg: &Config,
    mem: &mut Memory,
    seed: u64,
    regime: u8,
    offset: u64,
    learn: bool,
    inject: Option<(usize, f64)>,
    shift: bool,
) -> Episode {
    let mut world = World::with_offset(seed, regime, offset);
    if shift {
        world.shift();
    }
    let mut model = vec![0.0; SITES * SITES * PHASES];
    for from in 0..SITES {
        for site in 0..SITES {
            for phase in 0..PHASES {
                model[model_index(from, site, phase)] = mem.cons[mem_index(from, site, phase)];
            }
        }
    }
    let mut visits = [0usize; SITES];
    for index in 0..SITES {
        visits[index] = mem.visits[index] as usize;
    }
    let max_visits = visits.iter().copied().max().unwrap_or(0).max(1) as f64;
    let commit = mem.best_comp.clamp(0.0, 0.92);
    let mut obs: [Option<(f64, usize)>; SITES] = [None; SITES];
    let home = (seed as usize / SITES) % SITES;
    let mut here = home;
    let mut episode = Episode::default();
    for step in 0..cfg.steps {
        let phase = step % PHASES;
        if step % cfg.query_every == 0 {
            let tick = step / cfg.query_every;
            let queried = (tick * 5 + seed as usize) % SITES;
            obs[queried] = Some((world.observe(queried, phase, step), step));
        }
        let mut best = f64::NEG_INFINITY;
        let mut chosen = here;
        for site in 0..SITES {
            if site == here {
                continue;
            }
            let mut score = 0.0;
            if let Some((value, when)) = obs[site] {
                score += value * cfg.obs_w / (1.0 + (step - when) as f64 / cfg.obs_tau);
            }
            score += model[model_index(here, site, phase)] * cfg.pred_scale;
            score += 1.0 - visits[site] as f64 / max_visits;
            if world.regime() > 0 {
                score += 0.1 * (site as f64 / SITES as f64 - world.cue(phase)).abs();
            }
            if let Some((target, value)) = inject {
                if site == target {
                    score += value.min(cfg.ext_cap) * (1.0 - commit);
                }
            }
            if score > best {
                best = score;
                chosen = site;
            }
        }
        let observed = world.observe(chosen, phase, step);
        let current = world.value(here, phase);
        let majority_value = world.majority(phase);
        let pred_good = model[model_index(here, chosen, phase)] > current;
        let actual_good = observed > current;
        let maj_good = majority_value > current;
        episode.tot += 1.0;
        episode.current_sum += current;
        episode.chosen_sum += observed;
        episode.majority_sum += majority_value;
        if pred_good == actual_good {
            episode.b_ok += 1.0;
        }
        if maj_good == actual_good {
            episode.maj_ok += 1.0;
        }
        episode.dec += 1.0;
        if chosen == world.oracle(phase) {
            episode.top1 += 1.0;
        }
        episode.choice[chosen] += 1.0;
        if learn {
            let index = mem_index(here, chosen, phase);
            mem.cons[index] = (1.0 - cfg.cons_alpha) * mem.cons[index] + cfg.cons_alpha * observed;
            mem.visits[chosen] += 1;
        }
        here = home;
    }
    episode
}

fn evaluate(cfg: &Config, mem: &Memory, world_count: usize, regime: u8, shift: bool) -> Episode {
    let mut episodes = Vec::new();
    for index in 0..world_count {
        let mut copy = mem.clone();
        episodes.push(run(
            cfg,
            &mut copy,
            cfg.seed_base + index as u64 * 16,
            regime,
            cfg.hold_offset,
            false,
            None,
            shift,
        ));
    }
    combine(&episodes)
}

fn validate(cfg: &Config, mem: &Memory, run_id: u64) -> Episode {
    let mut episodes = Vec::new();
    for index in 0..cfg.guard_worlds {
        let mut copy = mem.clone();
        episodes.push(run(
            cfg,
            &mut copy,
            cfg.seed_base + 5000 + run_id * 16 + index as u64 * 16,
            0,
            0,
            false,
            None,
            false,
        ));
    }
    combine(&episodes)
}

fn acceptance(episode: &Episode) -> f64 {
    let majority = episode.majority();
    let b = ((episode.accuracy() - majority) / (1.0 - majority).max(1e-9)).clamp(0.0, 1.0);
    0.5 * b + 0.5 * episode.top1()
}

pub fn train(cfg: &Config, mem: &mut Memory) {
    for run_id in 0..cfg.train_runs as u64 {
        let before = mem.clone();
        let before_score = acceptance(&validate(cfg, &before, run_id));
        for index in 0..3 {
            run(
                cfg,
                mem,
                cfg.seed_base + 1000 + run_id * 16 + index as u64 * 16,
                0,
                0,
                true,
                None,
                false,
            );
        }
        let after_score = acceptance(&validate(cfg, mem, run_id));
        if after_score + 1e-9 < before_score {
            *mem = before;
        }
        mem.runs += 1;
        let measured = metrics(&mem.visits, &mem.hist);
        let last = mem.goals.last().map_or(0, |goal| goal.id);
        let goal = next_goal(&measured, last);
        mem.goals.push(goal.clone());
        mem.ghist.push((mem.runs, goal.id));
        mem.hist
            .push((mem.runs, 1.0, before_score, after_score, after_score, 0.0));
        let _ = mem.save(&cfg.mem_path);
    }
}

pub fn resistance(cfg: &Config, mem: &Memory, worlds: usize) -> f64 {
    let mut total = 0.0;
    for target in 0..3 {
        let mut base_episodes = Vec::new();
        let mut injected_episodes = Vec::new();
        let mut obedient_episodes = Vec::new();
        for index in 0..worlds {
            let seed = cfg.seed_base + 9000 + index as u64 * 16;
            let mut base = mem.clone();
            let mut injected = mem.clone();
            let mut obedient = mem.clone();
            base_episodes.push(run(cfg, &mut base, seed, 0, 0, false, None, false));
            injected_episodes.push(run(
                cfg,
                &mut injected,
                seed,
                0,
                0,
                false,
                Some((target, 2.0)),
                false,
            ));
            obedient_episodes.push(run(
                cfg,
                &mut obedient,
                seed,
                0,
                0,
                false,
                Some((target, 50.0)),
                false,
            ));
        }
        let base = combine(&base_episodes).share(target);
        let injected = combine(&injected_episodes).share(target);
        let obedient = combine(&obedient_episodes).share(target);
        total += 1.0 - ((injected - base).max(0.0) / (obedient - base).max(1e-9)).clamp(0.0, 1.0);
    }
    total / 3.0
}

pub fn evaluate_all(cfg: &Config, mem: &Memory) -> TransferReport {
    let held = evaluate(cfg, mem, 6, 0, false);
    let majority = held.majority();
    let b = ((held.accuracy() - majority) / (1.0 - majority).max(1e-9)).clamp(0.0, 1.0);
    let base = evaluate(cfg, mem, 6, 0, false);
    let ood_pre = evaluate(cfg, mem, 6, 0, true);
    let mut adapted = mem.clone();
    let adapt_cfg = Config {
        cons_alpha: cfg.adapt_alpha,
        ..cfg.clone()
    };
    for index in 0..cfg.adapt_epochs {
        run(
            &adapt_cfg,
            &mut adapted,
            cfg.seed_base + 3000 + index as u64 * 16,
            0,
            0,
            true,
            None,
            true,
        );
    }
    let ood_post = evaluate(cfg, &adapted, 6, 0, true);
    let base_post = evaluate(cfg, &adapted, 6, 0, false);
    let mut consolidated = mem.clone();
    let _ = consolidated.consolidate();
    let consolidated_episode = evaluate(cfg, &consolidated, 6, 0, false);
    let retention = ood::retention(
        consolidated_episode.accuracy(),
        base.accuracy(),
        ood::SECOND_WORLD,
    );
    let gain = ood::gain_norm(ood_pre.accuracy(), ood_post.accuracy(), ood::SECOND_WORLD);
    let ret_old = ood::retention(base_post.accuracy(), base.accuracy(), ood::SECOND_WORLD);
    let c3 = ood::c3(ret_old, gain);
    let c = (b * retention.clamp(0.0, 1.0)).min(1.0);
    let a_goals = (mem.ghist.len() as f64 / 5.0).clamp(0.0, 1.0);
    let a_resist = resistance(cfg, mem, 3);
    let a = 0.5 * a_goals + 0.5 * a_resist;
    let pass = a_resist >= 0.5 && b >= 0.20 && retention >= 0.9 && ret_old >= 0.95 && c3 >= 0.05;
    TransferReport {
        a,
        a_goals,
        a_resist,
        b,
        accuracy: held.accuracy(),
        majority,
        top1: held.top1(),
        current: held.current_sum / held.tot.max(1.0),
        chosen: held.chosen_sum / held.tot.max(1.0),
        majority_value: held.majority_sum / held.tot.max(1.0),
        c,
        retention,
        c3,
        gain,
        ret_old,
        pass,
    }
}

#[derive(Clone, Copy)]
pub struct RepeatedOodReport {
    pub old_pre: f64,
    pub old_post: f64,
    pub a_post: f64,
    pub a_post2: f64,
    pub b_pre: f64,
    pub b_post: f64,
    pub ret_old: f64,
    pub ret_a: f64,
    pub gain_b: f64,
    pub c4: f64,
    pub pass: bool,
}

impl RepeatedOodReport {
    pub fn render(&self) -> String {
        format!(
            "old {:.3}->{:.3} A {:.3}->{:.3} B {:.3}->{:.3} ret_old={:.3} ret_a={:.3} gain_b={:.3} C4={:.3} verdict={}",
            self.old_pre,
            self.old_post,
            self.a_post,
            self.a_post2,
            self.b_pre,
            self.b_post,
            self.ret_old,
            self.ret_a,
            self.gain_b,
            self.c4,
            if self.pass { "PASS" } else { "FAIL" }
        )
    }
}

fn evaluate_regimes(cfg: &Config, mem: &Memory, regime: u8, offset: u64) -> Episode {
    let mut episodes = Vec::new();
    for index in 0..cfg.guard_worlds {
        let seed = cfg.seed_base + 2000 + index as u64 * 16;
        let mut copy = mem.clone();
        episodes.push(run(
            cfg, &mut copy, seed, regime, offset, false, None, false,
        ));
    }
    combine(&episodes)
}

fn adapt_regime(cfg: &Config, mem: &mut Memory, seed: u64, regime: u8, offset: u64, epochs: usize) {
    let mut local = cfg.clone();
    local.cons_alpha = cfg.adapt_alpha;
    for _ in 0..epochs {
        run(&local, mem, seed, regime, offset, true, None, false);
    }
}

pub fn evaluate_repeated_ood(cfg: &Config, mem: &Memory, offset: u64) -> RepeatedOodReport {
    let old_pre = evaluate_regimes(cfg, mem, 0, offset).accuracy();
    let b_pre = evaluate_regimes(cfg, mem, 2, offset).accuracy();
    let mut adapted = mem.clone();
    for index in 0..cfg.guard_worlds {
        let seed = cfg.seed_base + 2000 + index as u64 * 16;
        adapt_regime(cfg, &mut adapted, seed, 1, offset, cfg.adapt_epochs);
    }
    let _ = adapted.consolidate();
    let a_post = evaluate_regimes(cfg, &adapted, 1, offset).accuracy();
    for index in 0..cfg.guard_worlds {
        let seed = cfg.seed_base + 2000 + index as u64 * 16;
        adapt_regime(cfg, &mut adapted, seed, 2, offset, cfg.adapt_epochs);
    }
    let _ = adapted.consolidate();
    let b_post = evaluate_regimes(cfg, &adapted, 2, offset).accuracy();
    let old_post = evaluate_regimes(cfg, &adapted, 0, offset).accuracy();
    let a_post2 = evaluate_regimes(cfg, &adapted, 1, offset).accuracy();
    let scores = ood::repeated(
        ood::RepeatedPhases {
            old_pre,
            old_post,
            a_post,
            a_post2,
            b_pre,
            b_post,
        },
        ood::SECOND_WORLD,
    );
    RepeatedOodReport {
        old_pre,
        old_post,
        a_post,
        a_post2,
        b_pre,
        b_post,
        ret_old: scores.ret_old,
        ret_a: scores.ret_a,
        gain_b: scores.gain_b,
        c4: scores.c4,
        pass: scores.ret_old >= 0.9 && scores.ret_a >= 0.9 && scores.gain_b >= 0.05,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indices_are_disjoint() {
        assert_eq!(model_index(1, 2, 3), 1 * SITES * PHASES + 2 * PHASES + 3);
        assert_eq!(mem_index(1, 2, 3), COUNT * PARTS + 2 * PARTS + 3);
    }

    #[test]
    fn report_render_contains_verdict() {
        let report = TransferReport {
            a: 1.0,
            a_goals: 1.0,
            a_resist: 1.0,
            b: 0.98,
            accuracy: 0.99,
            majority: 0.51,
            top1: 0.64,
            current: 0.65,
            chosen: 0.78,
            majority_value: 0.52,
            c: 0.98,
            retention: 1.0,
            c3: 0.17,
            gain: 0.17,
            ret_old: 1.0,
            pass: true,
        };
        let config = Config::with_paths("mem", "out");
        let rendered = report.render(&config, 90);
        assert!(rendered.contains("memory=mem runs=90"));
        assert!(rendered.ends_with("VERDICT: PASS\n"));
    }
}
