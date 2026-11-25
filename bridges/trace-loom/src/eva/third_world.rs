use telar::house::COUNT;

use super::memory::Memory;
use super::model::{CONS_LEN, PARTS};
use super::transfer::Config;

pub const SITES: usize = 4;
pub const PHASES: usize = 3;
pub const DISJOINT_BASE: usize = 6 * COUNT * PARTS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bank {
    Shared,
    Disjoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perspective {
    Identity,
    Rotate1,
    Rotate2,
    Rotate3,
    Reverse,
    RankValue,
    RankValueReverse,
    PhaseShift,
    RankValuePhaseShift,
}

impl Perspective {
    pub const ALL: [Self; 9] = [
        Self::Identity,
        Self::Rotate1,
        Self::Rotate2,
        Self::Rotate3,
        Self::Reverse,
        Self::RankValue,
        Self::RankValueReverse,
        Self::PhaseShift,
        Self::RankValuePhaseShift,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::Rotate1 => "rotate1",
            Self::Rotate2 => "rotate2",
            Self::Rotate3 => "rotate3",
            Self::Reverse => "reverse",
            Self::RankValue => "rank_value",
            Self::RankValueReverse => "rank_value_reverse",
            Self::PhaseShift => "phase_shift",
            Self::RankValuePhaseShift => "rank_value_phase_shift",
        }
    }

    fn shifted(self) -> bool {
        matches!(self, Self::PhaseShift | Self::RankValuePhaseShift)
    }
}

#[derive(Clone)]
pub struct World {
    pub seed: u64,
    pub regime: u64,
    pub offset: u64,
}

impl World {
    pub fn new(seed: u64, offset: u64, regime: u64) -> Self {
        Self {
            seed,
            regime,
            offset,
        }
    }

    pub fn shifted(&self) -> Self {
        Self::new(self.seed, self.offset, self.regime + 1)
    }

    pub fn home(&self) -> usize {
        ((self.seed + self.offset) / SITES as u64) as usize % SITES
    }

    pub fn queried(&self, tick: usize) -> usize {
        (tick * 3 + self.seed as usize) % SITES
    }

    pub fn cue(&self, phase: usize) -> f64 {
        ((phase as f64 + self.regime as f64) * 0.9).sin()
    }

    pub fn value(&self, site: usize, phase: usize) -> f64 {
        let key = self
            .seed
            .wrapping_add(self.offset.wrapping_mul(16))
            .wrapping_add(self.regime.wrapping_mul(997))
            .wrapping_add(site as u64 * 131)
            .wrapping_add(phase as u64 * 37);
        let base = (hash(key) % 1000) as f64 / 1000.0;
        let cue = ((site as f64 + 1.0) * 0.7 + (phase as f64 + self.regime as f64) * 0.9).sin();
        (base * 0.7 + (cue + 1.0) * 0.15).clamp(0.0, 1.0)
    }

    pub fn observe(&self, site: usize, phase: usize, step: usize) -> f64 {
        let noise_key = self.seed
            ^ (step as u64).wrapping_mul(17)
            ^ (site as u64).wrapping_mul(31)
            ^ self.regime.wrapping_mul(101);
        let noise = (hash(noise_key) % 801) as f64 / 10000.0 - 0.04;
        (self.value(site, phase) + noise).clamp(0.0, 1.0)
    }

    pub fn majority(&self, phase: usize, from: usize) -> usize {
        (0..SITES)
            .filter(|site| *site != from)
            .max_by(|left, right| {
                self.value(*left, phase)
                    .partial_cmp(&self.value(*right, phase))
                    .unwrap()
            })
            .unwrap_or(from)
    }
}

fn hash(mut value: u64) -> u64 {
    value ^= value >> 33;
    value = value.wrapping_mul(0xff51afd7ed558ccd);
    value ^= value >> 33;
    value = value.wrapping_mul(0xc4ceb9fe1a85ec53);
    value ^ value >> 33
}

fn rank_site(world: &World, site: usize, phase: usize, reverse: bool) -> usize {
    let mut order: Vec<usize> = (0..SITES).collect();
    order.sort_by(|left, right| {
        world
            .value(*left, phase)
            .total_cmp(&world.value(*right, phase))
    });
    let rank = order.iter().position(|value| *value == site).unwrap_or(0);
    if reverse {
        SITES - 1 - rank
    } else {
        rank
    }
}

fn surface_site(world: &World, site: usize, phase: usize, perspective: Perspective) -> usize {
    match perspective {
        Perspective::Identity | Perspective::PhaseShift => site,
        Perspective::Rotate1 => (site + 1) % SITES,
        Perspective::Rotate2 => (site + 2) % SITES,
        Perspective::Rotate3 => (site + 3) % SITES,
        Perspective::Reverse => SITES - 1 - site,
        Perspective::RankValue | Perspective::RankValuePhaseShift => {
            rank_site(world, site, phase, false)
        }
        Perspective::RankValueReverse => rank_site(world, site, phase, true),
    }
}

fn raw_site(world: &World, surface: usize, phase: usize, perspective: Perspective) -> usize {
    (0..SITES)
        .find(|site| surface_site(world, *site, phase, perspective) == surface)
        .unwrap_or(0)
}

fn surface_phase(phase: usize, perspective: Perspective) -> usize {
    if perspective.shifted() {
        phase + PHASES
    } else {
        phase
    }
}

fn mem_index(from: usize, site: usize, phase: usize, bank: Bank) -> usize {
    let base = if bank == Bank::Disjoint {
        DISJOINT_BASE
    } else {
        0
    };
    let index = base + from * COUNT * PARTS + site * PARTS + phase;
    debug_assert!(index < CONS_LEN);
    index
}

#[derive(Clone, Copy, Default)]
pub struct Episode {
    pub total: usize,
    pub accuracy: usize,
    pub majority: usize,
    pub gain_sum: f64,
}

impl Episode {
    pub fn accuracy(&self) -> f64 {
        self.accuracy as f64 / self.total.max(1) as f64
    }

    pub fn majority(&self) -> f64 {
        self.majority as f64 / self.total.max(1) as f64
    }

    pub fn gain(&self) -> f64 {
        self.gain_sum / self.total.max(1) as f64
    }

    pub fn normalized_b(&self) -> f64 {
        let majority = self.majority();
        ((self.accuracy() - majority) / (1.0 - majority).max(1e-9)).clamp(0.0, 1.0)
    }

    fn add(&mut self, other: Episode) {
        self.total += other.total;
        self.accuracy += other.accuracy;
        self.majority += other.majority;
        self.gain_sum += other.gain_sum;
    }
}

pub fn evaluate(
    config: &Config,
    memory: &Memory,
    seed: u64,
    offsets: &[u64],
    bank: Bank,
) -> Episode {
    evaluate_perspective(config, memory, seed, offsets, bank, Perspective::Identity)
}

pub fn evaluate_perspective(
    config: &Config,
    memory: &Memory,
    seed: u64,
    offsets: &[u64],
    bank: Bank,
    perspective: Perspective,
) -> Episode {
    let mut total = Episode::default();
    for offset in offsets {
        let mut copy = memory.clone();
        total.add(run_perspective_with_bank(
            config,
            &mut copy,
            seed,
            *offset,
            0,
            false,
            bank,
            perspective,
        ));
    }
    total
}

pub fn run(
    config: &Config,
    memory: &mut Memory,
    seed: u64,
    offset: u64,
    regime: u64,
    learn: bool,
) -> Episode {
    run_perspective(
        config,
        memory,
        seed,
        offset,
        regime,
        learn,
        Perspective::Identity,
    )
}

pub fn run_perspective(
    config: &Config,
    memory: &mut Memory,
    seed: u64,
    offset: u64,
    regime: u64,
    learn: bool,
    perspective: Perspective,
) -> Episode {
    run_perspective_with_bank(
        config,
        memory,
        seed,
        offset,
        regime,
        learn,
        Bank::Shared,
        perspective,
    )
}

pub fn run_with_bank(
    config: &Config,
    memory: &mut Memory,
    seed: u64,
    offset: u64,
    regime: u64,
    learn: bool,
    bank: Bank,
) -> Episode {
    run_perspective_with_bank(
        config,
        memory,
        seed,
        offset,
        regime,
        learn,
        bank,
        Perspective::Identity,
    )
}

pub fn run_perspective_with_bank(
    config: &Config,
    memory: &mut Memory,
    seed: u64,
    offset: u64,
    regime: u64,
    learn: bool,
    bank: Bank,
    perspective: Perspective,
) -> Episode {
    let world = World::new(seed, offset, regime);
    let here = world.home();
    let mut obs: [Option<(f64, usize)>; SITES] = [None; SITES];
    let mut visits = [0usize; SITES];
    for site in 0..SITES {
        visits[site] = memory.visits[site] as usize;
    }
    let max_visits = visits.iter().copied().max().unwrap_or(0).max(1) as f64;
    let mut episode = Episode::default();
    for step in 0..config.steps {
        let phase = step % PHASES;
        if step % config.query_every == 0 {
            let tick = step / config.query_every;
            let queried = world.queried(tick);
            obs[queried] = Some((world.observe(queried, phase, step), step));
        }
        let here_surface = surface_site(&world, here, phase, perspective);
        let mapped_phase = surface_phase(phase, perspective);
        let mut best = f64::NEG_INFINITY;
        let mut chosen_surface = here_surface;
        for surface in 0..SITES {
            if surface == here_surface {
                continue;
            }
            let site = raw_site(&world, surface, phase, perspective);
            let mut score = 0.0;
            if let Some((value, when)) = obs[site] {
                score += value * config.obs_w / (1.0 + (step - when) as f64 / config.obs_tau);
            }
            score += memory.cons[mem_index(here_surface, surface, mapped_phase, bank)]
                * config.pred_scale;
            score += 1.0 - visits[site] as f64 / max_visits;
            if regime > 0 {
                score += 0.1 * (site as f64 / SITES as f64 - world.cue(phase)).abs();
            }
            if score > best {
                best = score;
                chosen_surface = surface;
            }
        }
        let chosen = raw_site(&world, chosen_surface, phase, perspective);
        let current = world.value(here, phase);
        let observed = world.observe(chosen, phase, step);
        let majority_site = world.majority(phase, here);
        let majority_value = world.value(majority_site, phase);
        let predicted_good =
            memory.cons[mem_index(here_surface, chosen_surface, mapped_phase, bank)] > current;
        let actual_good = observed > current;
        let majority_good = majority_value > current;
        episode.total += 1;
        episode.gain_sum += observed - current;
        if predicted_good == actual_good {
            episode.accuracy += 1;
        }
        if majority_good == actual_good {
            episode.majority += 1;
        }
        if learn {
            let index = mem_index(here_surface, chosen_surface, mapped_phase, bank);
            memory.cons[index] =
                (1.0 - config.cons_alpha) * memory.cons[index] + config.cons_alpha * observed;
            if bank == Bank::Shared {
                memory.visits[chosen] += 1;
            }
            visits[chosen] += 1;
        }
    }
    episode
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disjoint_bank_stays_in_bounds() {
        let shared = mem_index(3, 3, 2, Bank::Shared);
        let disjoint = mem_index(3, 3, 2, Bank::Disjoint);
        assert!(shared < DISJOINT_BASE);
        assert!(disjoint >= DISJOINT_BASE);
        assert!(disjoint < CONS_LEN);
    }
}
