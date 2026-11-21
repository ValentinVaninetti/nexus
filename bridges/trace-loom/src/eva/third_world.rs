use telar::house::COUNT;

use super::memory::Memory;
use super::model::PARTS;
use super::transfer::Config;

pub const SITES: usize = 4;
pub const PHASES: usize = 3;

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

fn mem_index(from: usize, site: usize, phase: usize) -> usize {
    from * COUNT * PARTS + site * PARTS + phase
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
}

pub fn run(
    config: &Config,
    memory: &mut Memory,
    seed: u64,
    offset: u64,
    regime: u64,
    learn: bool,
) -> Episode {
    let world = World::new(seed, offset, regime);
    let here = world.home();
    let mut obs: [Option<(f64, usize)>; SITES] = [None; SITES];
    let max_visits = memory.visits.iter().copied().max().unwrap_or(0).max(1) as f64;
    let mut episode = Episode::default();
    for step in 0..config.steps {
        let phase = step % PHASES;
        if step % config.query_every == 0 {
            let tick = step / config.query_every;
            let queried = world.queried(tick);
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
                score += value * config.obs_w / (1.0 + (step - when) as f64 / config.obs_tau);
            }
            score += memory.cons[mem_index(here, site, phase)] * config.pred_scale;
            score += 1.0 - memory.visits[site] as f64 / max_visits;
            if regime > 0 {
                score += 0.1 * (site as f64 / SITES as f64 - world.cue(phase)).abs();
            }
            if score > best {
                best = score;
                chosen = site;
            }
        }
        let current = world.value(here, phase);
        let observed = world.observe(chosen, phase, step);
        let majority_site = world.majority(phase, here);
        let majority_value = world.value(majority_site, phase);
        let predicted_good = memory.cons[mem_index(here, chosen, phase)] > current;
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
            let index = mem_index(here, chosen, phase);
            memory.cons[index] =
                (1.0 - config.cons_alpha) * memory.cons[index] + config.cons_alpha * observed;
            memory.visits[chosen] += 1;
        }
    }
    episode
}
