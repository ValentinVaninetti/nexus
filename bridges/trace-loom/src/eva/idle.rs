use std::fs;
use std::path::Path;

pub const IDLE_MEMORY_FILE: &str = "eva_idle_memory.txt";

#[derive(Clone, Default)]
pub struct IdleMemory {
    pub cycles: u64,
    pub triggers: u64,
    pub skips: u64,
    pub stops: u64,
    pub last_check: u64,
    pub last_trigger: u64,
    pub last_activity: u64,
    pub last_cycle: u64,
    pub best_score: f64,
    pub consecutive_failures: u64,
    pub stagnant: u64,
    pub stopped: bool,
    pub last_stop_reason: String,
}

impl IdleMemory {
    pub fn load(path: &Path) -> Self {
        let Ok(contents) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut memory = Self::default();
        for line in contents.lines() {
            let Some((key, value)) = line.split_once(' ') else {
                continue;
            };
            match key {
                "best_score" => {
                    if let Ok(parsed) = value.parse::<f64>() {
                        memory.best_score = parsed;
                    }
                }
                "stopped" => memory.stopped = value == "true",
                "last_stop_reason" => memory.last_stop_reason = value.to_string(),
                "cycles" => memory.cycles = value.parse().unwrap_or(0),
                "triggers" => memory.triggers = value.parse().unwrap_or(0),
                "skips" => memory.skips = value.parse().unwrap_or(0),
                "stops" => memory.stops = value.parse().unwrap_or(0),
                "last_check" => memory.last_check = value.parse().unwrap_or(0),
                "last_trigger" => memory.last_trigger = value.parse().unwrap_or(0),
                "last_activity" => memory.last_activity = value.parse().unwrap_or(0),
                "last_cycle" => memory.last_cycle = value.parse().unwrap_or(0),
                "consecutive_failures" => memory.consecutive_failures = value.parse().unwrap_or(0),
                "stagnant" => memory.stagnant = value.parse().unwrap_or(0),
                _ => {}
            }
        }
        memory
    }

    pub fn save(&self, path: &Path) {
        let contents = format!(
            "cycles {}\ntriggers {}\nskips {}\nstops {}\nlast_check {}\nlast_trigger {}\nlast_activity {}\nlast_cycle {}\nbest_score {:.6}\nconsecutive_failures {}\nstagnant {}\nstopped {}\nlast_stop_reason {}\n",
            self.cycles,
            self.triggers,
            self.skips,
            self.stops,
            self.last_check,
            self.last_trigger,
            self.last_activity,
            self.last_cycle,
            self.best_score,
            self.consecutive_failures,
            self.stagnant,
            self.stopped,
            if self.last_stop_reason.is_empty() {
                "none"
            } else {
                &self.last_stop_reason
            }
        );
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, contents);
    }

    pub fn snapshot(&self, runs_dir: &Path) {
        let version = self.triggers.max(1);
        let path = runs_dir.join(format!("eva_idle_memory_v{}.txt", version));
        self.save(&path);
    }

    pub fn record_trigger(&mut self, cycle: u64, now: u64, activity_age: u64) {
        self.cycles += 1;
        self.triggers += 1;
        self.last_check = now;
        self.last_trigger = now;
        self.last_activity = activity_age;
        self.last_cycle = cycle;
    }

    pub fn record_skip(&mut self, now: u64, activity_age: u64) {
        self.skips += 1;
        self.last_check = now;
        self.last_activity = activity_age;
    }

    pub fn reset_stop(&mut self) {
        self.stopped = false;
        self.stagnant = 0;
        self.consecutive_failures = 0;
        self.last_stop_reason.clear();
    }

    pub fn record_outcome(
        &mut self,
        pass: bool,
        final_score: f64,
        previous_best: f64,
        failure_limit: u64,
        stagnation_limit: u64,
        now: u64,
    ) -> Option<&'static str> {
        self.last_check = now;
        self.best_score = self.best_score.max(final_score);
        if final_score > previous_best + 1e-6 {
            self.stagnant = 0;
        } else {
            self.stagnant += 1;
        }
        if pass {
            self.consecutive_failures = 0;
        } else {
            self.consecutive_failures += 1;
        }
        let reason = if failure_limit > 0 && self.consecutive_failures >= failure_limit {
            Some("failures")
        } else if stagnation_limit > 0 && self.stagnant >= stagnation_limit {
            Some("stagnation")
        } else {
            None
        };
        if let Some(reason) = reason {
            self.stops += 1;
            self.stopped = true;
            self.last_stop_reason = reason.to_string();
        }
        reason
    }

    pub fn render(&self, memory_path: &Path, artifact_memory: &Path) -> String {
        format!(
            "triggers={} cycles={} skips={} stops={} last_check={} last_trigger={} last_activity={} last_cycle={} best_score={:.3} consecutive_failures={} stagnant={} stopped={} reason={} idle_memory={} artifact_memory={}\n",
            self.triggers,
            self.cycles,
            self.skips,
            self.stops,
            self.last_check,
            self.last_trigger,
            self.last_activity,
            self.last_cycle,
            self.best_score,
            self.consecutive_failures,
            self.stagnant,
            self.stopped,
            if self.last_stop_reason.is_empty() {
                "none"
            } else {
                &self.last_stop_reason
            },
            memory_path.display(),
            artifact_memory.display()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_save_and_trigger_roundtrip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(IDLE_MEMORY_FILE);
        let mut memory = IdleMemory::load(&path);
        memory.record_trigger(4, 100, 60);
        memory.save(&path);
        let loaded = IdleMemory::load(&path);
        assert_eq!(loaded.triggers, 1);
        assert_eq!(loaded.cycles, 1);
        assert_eq!(loaded.last_cycle, 4);
        assert_eq!(loaded.last_activity, 60);
    }

    #[test]
    fn stagnation_and_failure_rules_stop() {
        let mut memory = IdleMemory::default();
        assert_eq!(memory.record_outcome(true, 0.8, 0.0, 0, 2, 10), None);
        assert_eq!(memory.record_outcome(true, 0.7, 0.8, 0, 2, 11), None);
        assert_eq!(
            memory.record_outcome(true, 0.6, 0.8, 0, 2, 12),
            Some("stagnation")
        );
        assert_eq!(memory.stops, 1);
        assert_eq!(memory.last_stop_reason, "stagnation");

        let mut memory = IdleMemory::default();
        assert_eq!(memory.record_outcome(false, 0.7, 0.8, 2, 0, 20), None);
        assert_eq!(
            memory.record_outcome(false, 0.6, 0.8, 2, 0, 21),
            Some("failures")
        );
        assert_eq!(memory.consecutive_failures, 2);
    }

    #[test]
    fn reset_stop_clears_stop_state() {
        let mut memory = IdleMemory::default();
        assert_eq!(
            memory.record_outcome(false, 0.7, 0.8, 1, 0, 30),
            Some("failures")
        );
        memory.reset_stop();
        assert!(!memory.stopped);
        assert_eq!(memory.stagnant, 0);
        assert_eq!(memory.consecutive_failures, 0);
        assert!(memory.last_stop_reason.is_empty());
    }
}
