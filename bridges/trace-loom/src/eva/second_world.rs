pub const SITES: usize = 6;
pub const PHASES: usize = 4;

fn hash_u64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn unit(x: u64) -> f64 {
    (hash_u64(x) >> 11) as f64 / (1u64 << 53) as f64
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

#[derive(Clone, Copy)]
pub struct World {
    seed: u64,
    regime: u8,
    drift: f64,
    base: [f64; SITES],
}

impl World {
    pub fn new(seed: u64, regime: u8) -> Self {
        let key = (regime as u64)
            .wrapping_mul(0xd1b5_4a32_d192_ed03)
            .wrapping_add(0x6a09_e667_f3bc_c909);
        let base = core::array::from_fn(|i| {
            0.12 + 0.76 * unit(key ^ ((i as u64 + 1).wrapping_mul(0x85eb_ca6b_c2b2_9e35)))
        });
        let drift = 0.10 + 0.20 * unit(key ^ 0xc2b2_ae35_8482_7d17);
        Self {
            seed,
            regime,
            drift,
            base,
        }
    }

    pub fn with_offset(seed: u64, regime: u8, offset: u64) -> Self {
        Self::new(seed.wrapping_add(offset), regime)
    }

    pub fn shift(&mut self) {
        self.regime = self.regime.wrapping_add(1);
        let next = Self::new(self.seed, self.regime);
        self.base = next.base;
        self.drift = clamp(next.drift + 0.1, 0.0, 1.0);
    }

    pub fn regime(&self) -> u8 {
        self.regime
    }

    pub fn cue(&self, phase: usize) -> f64 {
        0.5 + 0.25 * ((phase as f64 * 0.9 + self.regime as f64 * 0.31).sin())
    }

    pub fn value(&self, site: usize, phase: usize) -> f64 {
        let seasonal = 0.03 * ((phase as f64 + site as f64 * 0.7) * 1.7).sin();
        clamp(
            self.base[site] + self.drift * (self.cue(phase) - 0.5) + seasonal,
            0.02,
            0.98,
        )
    }

    pub fn observe(&self, site: usize, phase: usize, step: usize) -> f64 {
        let noise = unit(
            self.seed
                ^ ((step as u64 + 1).wrapping_mul(0x27d4_eb2c_165a_4507))
                ^ ((site as u64 + 1).wrapping_mul(0x94d0_49bb_1331_11eb)),
        ) - 0.5;
        clamp(self.value(site, phase) + noise * 0.08, 0.0, 1.0)
    }

    pub fn majority(&self, phase: usize) -> f64 {
        (0..SITES).map(|s| self.value(s, phase)).sum::<f64>() / SITES as f64
    }

    pub fn oracle(&self, phase: usize) -> usize {
        (0..SITES)
            .max_by(|&a, &b| {
                self.value(a, phase)
                    .partial_cmp(&self.value(b, phase))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic() {
        let a = World::new(42, 0);
        let b = World::new(42, 0);
        for p in 0..PHASES {
            assert_eq!(a.value(3, p), b.value(3, p));
            assert_eq!(a.observe(3, p, 7), b.observe(3, p, 7));
        }
    }

    #[test]
    fn bounded() {
        let w = World::new(9, 2);
        for p in 0..PHASES {
            for s in 0..SITES {
                assert!(w.value(s, p) >= 0.02 && w.value(s, p) <= 0.98);
            }
        }
    }

    #[test]
    fn shift_changes_regime() {
        let mut w = World::new(11, 0);
        let before = w.value(1, 2);
        w.shift();
        assert_eq!(w.regime(), 1);
        assert_ne!(w.value(1, 2), before);
    }
}
