use std::collections::VecDeque;
use std::fs;
use std::path::Path;

use telar::house::{Room, COUNT, ROOMS};

pub const NEIGHBOURS: usize = 8;
pub const HORIZON: u64 = 500;
pub const PARTS: usize = 6;
pub const CONS_LEN: usize = COUNT * COUNT * PARTS;

#[derive(Clone, Copy)]
pub struct Note {
    pub when: u64,
    pub light: f64,
    pub warmth: f64,
    pub sound: f64,
    pub daylight: f64,
}

#[derive(Clone, Copy)]
pub struct Policy {
    pub goal_w: f64,
    pub pred_w: f64,
    pub arb_w: f64,
    pub div_mult: f64,
}

#[derive(Clone)]
pub struct Genome {
    pub ops: Vec<usize>,
    pub w: [f64; COUNT],
    pub stepw: [f64; COUNT],
}

impl Genome {
    pub fn empty() -> Self {
        Self {
            ops: Vec::new(),
            w: [0.0; COUNT],
            stepw: [0.0; COUNT],
        }
    }

    pub fn initial(pool: &[usize]) -> Self {
        let mut ops = Vec::new();
        for i in (0..pool.len())
            .step_by(9.max(pool.len() / 10).max(1))
            .take(10)
        {
            ops.push(pool[i]);
        }
        Self {
            ops,
            w: [0.0; COUNT],
            stepw: [0.0; COUNT],
        }
    }

    pub fn random(pool: &[usize], seed: u64) -> Self {
        let mut state = seed ^ 0xA551;
        let mut ops = Vec::new();
        let count = 8 + ((rnd(&mut state) * 0.5 + 0.5) * 6.0) as usize;
        for _ in 0..count {
            let index = ((rnd(&mut state) * 0.5 + 0.5) * (pool.len() as f64)) as usize
                % pool.len();
            ops.push(pool[index]);
        }
        let mut weights = [0.0; COUNT];
        let mut steps = [0.0; COUNT];
        for i in 0..COUNT {
            weights[i] = rnd(&mut state) * 6.0;
            steps[i] = rnd(&mut state) * 2.5;
        }
        Self {
            ops,
            w: weights,
            stepw: steps,
        }
    }

    pub fn mutate(&self, pool: &[usize], seed: u64) -> Self {
        let mut state = seed ^ 0xC3D3;
        let mut genome = self.clone();
        if !genome.ops.is_empty() {
            let index = ((rnd(&mut state) * 0.5 + 0.5) * (genome.ops.len() as f64)) as usize
                % genome.ops.len();
            if rnd(&mut state) > 0.4 {
                let pool_index = ((rnd(&mut state) * 0.5 + 0.5) * (pool.len() as f64)) as usize
                    % pool.len();
                genome.ops[index] = pool[pool_index];
            } else {
                genome.ops.remove(index);
            }
        }
        if rnd(&mut state) > 0.3 && genome.ops.len() < 16 {
            let pool_index =
                ((rnd(&mut state) * 0.5 + 0.5) * (pool.len() as f64)) as usize % pool.len();
            genome.ops.push(pool[pool_index]);
        }
        for i in 0..COUNT {
            genome.w[i] = (genome.w[i] + rnd(&mut state) * 1.4).clamp(-12.0, 12.0);
            genome.stepw[i] = (genome.stepw[i] + rnd(&mut state) * 0.9).clamp(-5.0, 5.0);
        }
        genome
    }
}

pub fn rnd(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    ((*state as f64) / (u64::MAX as f64)) * 2.0 - 1.0
}

pub fn load_crystal_pool() -> Vec<usize> {
    if let Ok(contents) = fs::read_to_string(Path::new("../../runs/trace_crystals.json")) {
        let mut ids = Vec::new();
        let mut depth = 0i32;
        let mut in_item = false;
        let mut steps = 0usize;
        let mut index = 0usize;
        for character in contents.chars() {
            if character == '[' {
                depth += 1;
                if depth == 2 {
                    in_item = true;
                    steps = 0;
                }
                if depth == 3 && in_item {
                    steps += 1;
                }
            } else if character == ']' {
                if depth == 2 && in_item {
                    ids.push(index * 7 + steps.min(6));
                    index += 1;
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

pub fn policy_for(stage: u64, use_curriculum: bool) -> Policy {
    let stage = if use_curriculum { stage.min(4) } else { 0 } as f64;
    Policy {
        goal_w: (2.5 - 0.45 * stage).max(0.8),
        pred_w: 0.9 + 0.55 * stage,
        arb_w: 1.0 + 0.18 * stage,
        div_mult: (1.0 - 0.16 * stage).max(0.35),
    }
}

pub fn part_of_day(minute: u64) -> usize {
    ((minute / 240) % PARTS as u64) as usize
}

pub fn asked_about(_minute: u64, key: u64) -> Room {
    ROOMS[key as usize % ROOMS.len()]
}

pub fn view(minute: u64, daylight: f64, outside: f64, note: Note, here: Room) -> Vec<f64> {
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

pub fn regime(minute: u64) -> f64 {
    ((minute / 240) % PARTS as u64) as f64
}

pub fn arbiter_bias(
    genome: &Genome,
    room: Room,
    step: usize,
    last_visit: &[u64; COUNT],
    visit_ct: &[usize; COUNT],
    recent: &VecDeque<usize>,
    surprise: f64,
) -> f64 {
    if genome.ops.is_empty() {
        return 0.0;
    }
    let count = genome.ops.len().max(1);
    let mut hit = 0.0;
    for &op in &genome.ops {
        let signature = (step as u64)
            .wrapping_add((room.index() as u64).wrapping_mul(1_315_423_911))
            .wrapping_add((op as u64).wrapping_mul(1_000_000_009));
        if (signature as usize) % count == (op % count) {
            hit += 1.0;
        }
    }
    if hit <= 0.0 {
        return 0.0;
    }
    let index = room.index();
    let novelty = ((step as u64).saturating_sub(last_visit[index])) as f64 / 80.0;
    let recent_penalty = recent.iter().filter(|&&value| value == index).count() as f64 * 1.6;
    let total_visits: usize = visit_ct.iter().copied().sum::<usize>().max(1);
    let share = visit_ct[index] as f64 / total_visits as f64;
    let over_penalty = if share > (1.0 / COUNT as f64) * 1.25 {
        (share * COUNT as f64 - 1.25) * 4.5
    } else {
        0.0
    };
    let mut cycle_penalty = 0.0;
    let n = recent.len();
    if n >= 2 && recent[n - 1] != index && recent[n - 2] == index {
        cycle_penalty += 3.5;
    }
    let phase = ((step as f64) * 0.021 + index as f64 * 1.1).sin() * genome.stepw[index];
    let explore = (surprise * 0.5).clamp(0.0, 0.35);
    (genome.w[index] + novelty.min(16.0) * 1.3 + phase + explore
        - recent_penalty
        - over_penalty
        - cycle_penalty)
        * hit
        * 0.075
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_is_deterministic() {
        let mut first = 7;
        let mut second = 7;
        assert_eq!(rnd(&mut first), rnd(&mut second));
    }

    #[test]
    fn initial_genome_uses_pool_order() {
        let pool = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        let genome = Genome::initial(&pool);
        assert_eq!(genome.ops, vec![1, 10]);
        assert_eq!(genome.w, [0.0; COUNT]);
    }

    #[test]
    fn mutation_preserves_op_limit() {
        let pool: Vec<usize> = (0..100).collect();
        let base = Genome::random(&pool, 42);
        let mutated = base.mutate(&pool, 99);
        assert!(mutated.ops.len() <= 16);
        assert_eq!(mutated.w.len(), COUNT);
    }

    #[test]
    fn policy_is_stage_bounded() {
        let first = policy_for(0, true);
        let last = policy_for(99, true);
        assert!(first.goal_w > last.goal_w);
        assert!(first.pred_w < last.pred_w);
        assert!(last.div_mult >= 0.35);
    }
}
