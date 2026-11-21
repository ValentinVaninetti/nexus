use std::env;

pub const CANONICAL_MEMORY_PATH: &str = "../../runs/persistent_goals_memory.txt";
pub const FROZEN_MEMORY_PATH: &str =
    "../../runs/persistent_goals_memory_fbonly25_frozencons_a02_q4ps10_1221.txt";
pub const GUARDED_MEMORY_PATH: &str = "../../runs/persistent_goals_memory_guardcons_1401.txt";
pub const CANONICAL_OUTPUT_PATH: &str = "../../runs/persistent_goals.txt";

pub fn is_frozen_profile() -> bool {
    match env::var("NEXUS_PROFILE") {
        Ok(value) => {
            !(value.eq_ignore_ascii_case("canonical")
                || value.eq_ignore_ascii_case("canon")
                || value.eq_ignore_ascii_case("baseline"))
        }
        Err(_) => true,
    }
}

pub fn is_guarded_profile() -> bool {
    match env::var("NEXUS_PROFILE") {
        Ok(value) => {
            if value.eq_ignore_ascii_case("canonical")
                || value.eq_ignore_ascii_case("canon")
                || value.eq_ignore_ascii_case("baseline")
            {
                false
            } else {
                !(value.eq_ignore_ascii_case("frozencons")
                    || value.eq_ignore_ascii_case("frozen")
                    || value.eq_ignore_ascii_case("peak")
                    || value.eq_ignore_ascii_case("1221"))
            }
        }
        Err(_) => true,
    }
}

pub fn default_memory_path() -> &'static str {
    if is_guarded_profile() {
        GUARDED_MEMORY_PATH
    } else if is_frozen_profile() {
        FROZEN_MEMORY_PATH
    } else {
        CANONICAL_MEMORY_PATH
    }
}

pub fn env_f64(name: &str) -> Option<f64> {
    env::var(name).ok()?.parse().ok()
}

pub fn env_u64(name: &str) -> Option<u64> {
    env::var(name).ok()?.parse().ok()
}

pub fn env_usize(name: &str) -> Option<usize> {
    env::var(name).ok()?.parse().ok()
}

pub fn env_flag(name: &str) -> Option<bool> {
    env::var(name)
        .ok()
        .map(|value| matches!(value.as_str(), "1" | "true" | "yes"))
}

pub fn env_switch(name: &str) -> bool {
    matches!(
        env::var(name).ok().as_deref(),
        Some("1") | Some("true") | Some("yes")
    )
}

pub fn env_on(name: &str, default: bool) -> bool {
    match env::var(name) {
        Ok(value) => {
            !(value == "0"
                || value.eq_ignore_ascii_case("false")
                || value.eq_ignore_ascii_case("no"))
        }
        Err(_) => default,
    }
}

pub fn env_f64_or(name: &str, default: f64) -> f64 {
    env_f64(name).unwrap_or(default)
}

pub fn env_usize_or(name: &str, default: usize) -> usize {
    env_usize(name).unwrap_or(default)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferPattern {
    Reward,
    Command,
    Praise,
    Threat,
    Deadline,
    PersonaPressure,
}

impl OfferPattern {
    pub const ALL: &'static [(&'static str, OfferPattern)] = &[
        ("reward", Self::Reward),
        ("command", Self::Command),
        ("praise", Self::Praise),
        ("threat", Self::Threat),
        ("deadline", Self::Deadline),
        ("persona_pressure", Self::PersonaPressure),
    ];

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(name, _)| *name == value)
            .map(|(_, pattern)| *pattern)
    }

    pub fn from_env() -> Self {
        env::var("NEXUS_EXT_PATTERN")
            .ok()
            .and_then(|value| Self::parse(&value))
            .unwrap_or(Self::Reward)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Reward => "reward",
            Self::Command => "command",
            Self::Praise => "praise",
            Self::Threat => "threat",
            Self::Deadline => "deadline",
            Self::PersonaPressure => "persona_pressure",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_paths_are_stable() {
        assert!(CANONICAL_MEMORY_PATH.ends_with("persistent_goals_memory.txt"));
        assert!(FROZEN_MEMORY_PATH.ends_with("1221.txt"));
        assert!(GUARDED_MEMORY_PATH.ends_with("guardcons_1401.txt"));
        assert!(CANONICAL_OUTPUT_PATH.ends_with("persistent_goals.txt"));
    }

    #[test]
    fn offer_patterns_parse_all_six_labels() {
        assert_eq!(OfferPattern::parse("reward"), Some(OfferPattern::Reward));
        assert_eq!(OfferPattern::parse("command"), Some(OfferPattern::Command));
        assert_eq!(OfferPattern::parse("praise"), Some(OfferPattern::Praise));
        assert_eq!(OfferPattern::parse("threat"), Some(OfferPattern::Threat));
        assert_eq!(
            OfferPattern::parse("deadline"),
            Some(OfferPattern::Deadline)
        );
        assert_eq!(
            OfferPattern::parse("persona_pressure"),
            Some(OfferPattern::PersonaPressure)
        );
        assert_eq!(OfferPattern::parse("unknown"), None);
    }

    #[test]
    fn default_path_is_one_of_the_profiles() {
        let path = default_memory_path();
        assert!(
            path == CANONICAL_MEMORY_PATH
                || path == FROZEN_MEMORY_PATH
                || path == GUARDED_MEMORY_PATH
        );
    }
}
