#[derive(Clone, Copy)]
pub struct OodPolicy {
    pub ret_min: f64,
    pub ret_max: f64,
    pub gain_min: f64,
    pub gain_max: f64,
}

pub const FIRST_WORLD: OodPolicy = OodPolicy {
    ret_min: 0.0,
    ret_max: 1.5,
    gain_min: -1.0,
    gain_max: 1.0,
};

pub const SECOND_WORLD: OodPolicy = OodPolicy {
    ret_min: 0.0,
    ret_max: 1.5,
    gain_min: 0.0,
    gain_max: 1.0,
};

pub fn retention(post: f64, pre: f64, policy: OodPolicy) -> f64 {
    (post / pre.max(1e-9)).clamp(policy.ret_min, policy.ret_max)
}

pub fn gain_norm(pre: f64, post: f64, policy: OodPolicy) -> f64 {
    ((post - pre) / (1.0 - pre).max(1e-9)).clamp(policy.gain_min, policy.gain_max)
}

pub fn c3(retention: f64, gain: f64) -> f64 {
    (retention.clamp(0.0, 1.0) * gain.max(0.0)).min(1.0)
}

pub fn c4(ret_old: f64, ret_a: f64, gain_b: f64) -> f64 {
    (ret_old.clamp(0.0, 1.0) * ret_a.clamp(0.0, 1.0) * gain_b.max(0.0)).min(1.0)
}

#[derive(Clone, Copy)]
pub struct RepeatedPhases {
    pub old_pre: f64,
    pub old_post: f64,
    pub a_post: f64,
    pub a_post2: f64,
    pub b_pre: f64,
    pub b_post: f64,
}

#[derive(Clone, Copy)]
pub struct RepeatedScores {
    pub ret_old: f64,
    pub ret_a: f64,
    pub gain_b: f64,
    pub c4: f64,
}

pub fn repeated(phases: RepeatedPhases, policy: OodPolicy) -> RepeatedScores {
    let ret_old = retention(phases.old_post, phases.old_pre, policy);
    let ret_a = retention(phases.a_post2, phases.a_post, policy);
    let gain_b = gain_norm(phases.b_pre, phases.b_post, policy);
    let c4 = c4(ret_old, ret_a, gain_b);
    RepeatedScores {
        ret_old,
        ret_a,
        gain_b,
        c4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_world_formulas_match_existing_bounds() {
        let scores = repeated(
            RepeatedPhases {
                old_pre: 0.8,
                old_post: 0.76,
                a_post: 0.7,
                a_post2: 0.63,
                b_pre: 0.4,
                b_post: 0.5,
            },
            FIRST_WORLD,
        );
        assert!((scores.ret_old - 0.95).abs() < 1e-9);
        assert!((scores.ret_a - 0.9).abs() < 1e-9);
        assert!((scores.gain_b - (0.1 / 0.6)).abs() < 1e-9);
        assert!((scores.c4 - (0.95 * 0.9 * (0.1 / 0.6))).abs() < 1e-9);
    }

    #[test]
    fn second_world_gain_cannot_be_negative() {
        let scores = repeated(
            RepeatedPhases {
                old_pre: 0.9,
                old_post: 1.0,
                a_post: 0.8,
                a_post2: 0.8,
                b_pre: 0.7,
                b_post: 0.6,
            },
            SECOND_WORLD,
        );
        assert_eq!(scores.gain_b, 0.0);
        assert_eq!(scores.c4, 0.0);
        assert_eq!(scores.ret_old, 1.1111111111111112);
    }
}
