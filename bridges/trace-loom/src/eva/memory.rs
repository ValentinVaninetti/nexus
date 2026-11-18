use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use telar::house::COUNT;
use thiserror::Error;

use super::model::{Genome, CONS_LEN};

pub type HistoryRecord = (u64, f64, f64, f64, f64, f64);

#[derive(Debug, Error)]
pub enum MemoryError {
    #[error("failed to read memory {path}: {source}")]
    Read {
        path: String,
        #[source]
        source: io::Error,
    },
    #[error("failed to write memory {path}: {source}")]
    Write {
        path: String,
        #[source]
        source: io::Error,
    },
}

#[derive(Clone)]
pub struct Goal {
    pub id: u64,
    pub metric: String,
    pub target: f64,
}

#[derive(Clone, Copy)]
pub struct Metrics {
    pub coverage: f64,
    pub balance: f64,
    pub competence: f64,
    pub surprise: f64,
}

#[derive(Clone)]
pub struct Memory {
    pub runs: u64,
    pub stage: u64,
    pub comp_runs: u64,
    pub best_comp: f64,
    pub resist: f64,
    pub agg_n: u64,
    pub agg_act: f64,
    pub agg_cons: f64,
    pub agg_surp: f64,
    pub agg_top: f64,
    pub genome: Genome,
    pub visits: [u64; COUNT],
    pub fallback: Vec<f64>,
    pub cons: Vec<f64>,
    pub goals: Vec<Goal>,
    pub active: usize,
    pub hist: Vec<HistoryRecord>,
    pub ghist: Vec<(u64, u64)>,
    pub day_g: f64,
    pub day_xx: f64,
    pub day_xy: f64,
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

impl Memory {
    pub fn new() -> Self {
        Self {
            runs: 0,
            stage: 0,
            comp_runs: 0,
            best_comp: 0.0,
            resist: 0.0,
            agg_n: 0,
            agg_act: 0.0,
            agg_cons: 0.0,
            agg_surp: 0.0,
            agg_top: 0.0,
            genome: Genome::empty(),
            visits: [0; COUNT],
            fallback: vec![0.0; COUNT * super::model::PARTS * COUNT],
            cons: vec![0.0; CONS_LEN],
            goals: vec![Goal {
                id: 0,
                metric: "coverage".into(),
                target: 1.0,
            }],
            active: 0,
            hist: Vec::new(),
            ghist: Vec::new(),
            day_g: 0.0,
            day_xx: 0.0,
            day_xy: 0.0,
        }
    }

    pub fn load(path: &str) -> Result<Option<Self>, MemoryError> {
        let contents = match fs::read_to_string(path) {
            Ok(contents) => contents,
            Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => {
                return Err(MemoryError::Read {
                    path: path.to_string(),
                    source,
                })
            }
        };
        let mut memory = Self::new();
        memory.goals.clear();
        let mut found_runs = false;
        for line in contents.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.is_empty() {
                continue;
            }
            match fields[0] {
                "runs" => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.runs = value;
                        found_runs = true;
                    }
                }
                "stage" => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.stage = value;
                    }
                }
                "best_comp" => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.best_comp = value;
                    }
                }
                "resist" => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.resist = value;
                    }
                }
                "comp_runs" => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.comp_runs = value;
                    }
                }
                "agg" => {
                    if fields.len() >= 6 {
                        memory.agg_n = fields[1].parse().unwrap_or(0);
                        memory.agg_act = fields[2].parse().unwrap_or(0.0);
                        memory.agg_cons = fields[3].parse().unwrap_or(0.0);
                        memory.agg_surp = fields[4].parse().unwrap_or(0.0);
                        memory.agg_top = fields[5].parse().unwrap_or(0.0);
                    }
                }
                "ops" => {
                    memory.genome.ops = fields[1..]
                        .iter()
                        .filter_map(|value| value.parse().ok())
                        .collect();
                }
                "w" => {
                    for (index, value) in fields[1..].iter().enumerate() {
                        if index < COUNT {
                            memory.genome.w[index] = value.parse().unwrap_or(0.0);
                        }
                    }
                }
                "stepw" => {
                    for (index, value) in fields[1..].iter().enumerate() {
                        if index < COUNT {
                            memory.genome.stepw[index] = value.parse().unwrap_or(0.0);
                        }
                    }
                }
                "visits" => {
                    for (index, value) in fields[1..].iter().enumerate() {
                        if index < COUNT {
                            memory.visits[index] = value.parse().unwrap_or(0);
                        }
                    }
                }
                "fallback" => {
                    for (index, value) in fields[1..].iter().enumerate() {
                        if index < memory.fallback.len() {
                            memory.fallback[index] = value.parse().unwrap_or(0.0);
                        }
                    }
                }
                "fallback_sparse" => {
                    load_sparse(&fields[1..], &mut memory.fallback);
                }
                "cons" => {
                    for (index, value) in fields[1..].iter().enumerate() {
                        if index < memory.cons.len() {
                            memory.cons[index] = value.parse().unwrap_or(0.0);
                        }
                    }
                }
                "cons_sparse" => {
                    load_sparse(&fields[1..], &mut memory.cons);
                }
                "active" => {
                    if let Some(value) = fields.get(1).and_then(|value| value.parse().ok()) {
                        memory.active = value;
                    }
                }
                "goal" => {
                    if fields.len() >= 4 {
                        if let (Ok(id), Ok(target)) = (fields[1].parse(), fields[3].parse()) {
                            memory.goals.push(Goal {
                                id,
                                metric: fields[2].to_string(),
                                target,
                            });
                        }
                    }
                }
                "daygain" => {
                    if fields.len() >= 4 {
                        memory.day_g = fields[1].parse().unwrap_or(0.0);
                        memory.day_xx = fields[2].parse().unwrap_or(0.0);
                        memory.day_xy = fields[3].parse().unwrap_or(0.0);
                    }
                }
                "ghist" => {
                    if fields.len() >= 3 {
                        if let (Ok(run), Ok(goal)) = (fields[1].parse(), fields[2].parse()) {
                            memory.ghist.push((run, goal));
                        }
                    }
                }
                "hist" => {
                    if fields.len() >= 7 {
                        if let (Ok(run), Ok(rooms), Ok(top), Ok(action), Ok(cons), Ok(surprise)) = (
                            fields[1].parse(),
                            fields[2].parse(),
                            fields[3].parse(),
                            fields[4].parse(),
                            fields[5].parse(),
                            fields[6].parse(),
                        ) {
                            memory.hist.push((run, rooms, top, action, cons, surprise));
                        }
                    }
                }
                _ => {}
            }
        }
        if memory.goals.is_empty() {
            memory.goals.push(Goal {
                id: 0,
                metric: "coverage".into(),
                target: 1.0,
            });
            memory.active = 0;
        }
        if memory.active >= memory.goals.len() {
            memory.active = memory.goals.len() - 1;
        }
        Ok(found_runs.then_some(memory))
    }

    pub fn serialize(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!(
            "version 1\nruns {}\nstage {}\ncomp_runs {}\nbest_comp {:.4}\nresist {:.4}\nagg {} {:.4} {:.4} {:.4} {:.4}\n",
            self.runs,
            self.stage,
            self.comp_runs,
            self.best_comp,
            self.resist,
            self.agg_n,
            self.agg_act,
            self.agg_cons,
            self.agg_surp,
            self.agg_top
        ));
        output.push_str(&format!(
            "ops {}\n",
            self.genome
                .ops
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        ));
        output.push_str(&format!(
            "w {}\n",
            self.genome
                .w
                .iter()
                .map(|value| format!("{:.6}", value))
                .collect::<Vec<_>>()
                .join(" ")
        ));
        output.push_str(&format!(
            "stepw {}\n",
            self.genome
                .stepw
                .iter()
                .map(|value| format!("{:.6}", value))
                .collect::<Vec<_>>()
                .join(" ")
        ));
        output.push_str(&format!(
            "visits {}\n",
            self.visits
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()
                .join(" ")
        ));
        output.push_str(&sparse("fallback", &self.fallback));
        output.push_str(&sparse("cons", &self.cons));
        output.push_str(&format!("active {}\n", self.active));
        for goal in &self.goals {
            output.push_str(&format!(
                "goal {} {} {:.4}\n",
                goal.id, goal.metric, goal.target
            ));
        }
        for record in &self.hist {
            output.push_str(&format!(
                "hist {} {:.4} {:.4} {:.4} {:.4} {:.4}\n",
                record.0, record.1, record.2, record.3, record.4, record.5
            ));
        }
        for record in &self.ghist {
            output.push_str(&format!("ghist {} {}\n", record.0, record.1));
        }
        output.push_str(&format!(
            "daygain {:.6} {:.6} {:.6}\n",
            self.day_g, self.day_xx, self.day_xy
        ));
        output
    }

    pub fn save(&self, path: &str) -> Result<(), MemoryError> {
        fs::write(path, self.serialize()).map_err(|source| MemoryError::Write {
            path: path.to_string(),
            source,
        })
    }

    pub fn consolidate(&mut self) -> (usize, usize, usize, usize) {
        let before = self.serialize().len();
        let nonzero_before = self.fallback.iter().filter(|value| **value != 0.0).count()
            + self.cons.iter().filter(|value| **value != 0.0).count();
        for value in self.fallback.iter_mut() {
            if value.abs() < 0.05 {
                *value = 0.0;
            } else {
                *value = ((*value) * 10.0).round() / 10.0;
            }
        }
        for value in self.cons.iter_mut() {
            if value.abs() < 0.01 {
                *value = 0.0;
            } else {
                *value = ((*value) * 1000.0).round() / 1000.0;
            }
        }
        if self.hist.len() > 10 {
            let excess = self.hist.len() - 10;
            self.hist.drain(0..excess);
        }
        let after = self.serialize().len();
        let nonzero_after = self.fallback.iter().filter(|value| **value != 0.0).count()
            + self.cons.iter().filter(|value| **value != 0.0).count();
        (before, after, nonzero_before, nonzero_after)
    }
}

fn load_sparse(fields: &[&str], values: &mut [f64]) {
    for token in fields {
        if let Some((index, value)) = token.split_once(':') {
            if let (Ok(index), Ok(value)) = (index.parse::<usize>(), value.parse::<f64>()) {
                if index < values.len() {
                    values[index] = value;
                }
            }
        }
    }
}

fn sparse(name: &str, values: &[f64]) -> String {
    let precision = if name == "fallback" { 1 } else { 3 };
    let mut output = String::from(name);
    output.push_str("_sparse");
    for (index, value) in values.iter().enumerate() {
        if *value != 0.0 {
            output.push_str(&format!(
                " {}:{:.precision$}",
                index,
                value,
                precision = precision
            ));
        }
    }
    output.push('\n');
    output
}

pub struct MemoryLock(PathBuf);

impl Drop for MemoryLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn acquire_lock(path: &str) -> Option<MemoryLock> {
    if let Some(parent) = Path::new(path).parent() {
        let _ = fs::create_dir_all(parent);
    }
    for _ in 0..240 {
        if fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .is_ok()
        {
            return Some(MemoryLock(Path::new(path).to_path_buf()));
        }
        if let Ok(metadata) = fs::metadata(path) {
            if let Ok(modified) = metadata.modified() {
                if modified
                    .elapsed()
                    .map(|age| age.as_secs() > 60)
                    .unwrap_or(false)
                {
                    let _ = fs::remove_file(path);
                    continue;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    None
}

pub fn metrics(visits: &[u64; COUNT], hist: &[HistoryRecord]) -> Metrics {
    let known = visits.iter().filter(|&&value| value > 0).count();
    let coverage = known as f64 / COUNT as f64;
    let recent: Vec<_> = hist.iter().rev().take(5).cloned().collect();
    let balance = if recent.is_empty() {
        0.0
    } else {
        recent.iter().filter(|record| record.2 <= 0.28).count() as f64 / recent.len() as f64
    };
    let competence = if recent.is_empty() {
        0.0
    } else {
        let action: f64 = recent.iter().map(|record| record.3).sum::<f64>() / recent.len() as f64;
        let cons: f64 = recent.iter().map(|record| record.4).sum::<f64>() / recent.len() as f64;
        0.7 * action + 0.3 * cons
    };
    let surprise = if recent.is_empty() {
        1.0
    } else {
        recent.iter().map(|record| record.5).sum::<f64>() / recent.len() as f64
    };
    Metrics {
        coverage,
        balance,
        competence,
        surprise,
    }
}

pub fn progress(goal: &Goal, metrics: &Metrics) -> f64 {
    match goal.metric.as_str() {
        "coverage" => metrics.coverage,
        "competence" => metrics.competence,
        "low_surprise" => 1.0 - metrics.surprise,
        "balance" => metrics.balance,
        _ => 0.0,
    }
}

pub fn reached(goal: &Goal, metrics: &Metrics) -> bool {
    progress(goal, metrics) >= goal.target - 1e-9
}

pub fn next_goal(metrics: &Metrics, previous_id: u64) -> Goal {
    let id = previous_id + 1;
    if metrics.coverage < 1.0 {
        return Goal {
            id,
            metric: "coverage".into(),
            target: 1.0,
        };
    }
    if metrics.competence < 0.75 {
        return Goal {
            id,
            metric: "competence".into(),
            target: 0.75,
        };
    }
    if 1.0 - metrics.surprise < 0.65 {
        return Goal {
            id,
            metric: "low_surprise".into(),
            target: 0.65,
        };
    }
    if metrics.balance < 1.0 {
        return Goal {
            id,
            metric: "balance".into(),
            target: 1.0,
        };
    }
    let target = (metrics.competence + 0.05).min(0.92);
    Goal {
        id,
        metric: "competence".into(),
        target,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_memory_has_default_goal() {
        let memory = Memory::new();
        assert_eq!(memory.goals.len(), 1);
        assert_eq!(memory.active, 0);
        assert_eq!(memory.runs, 0);
    }

    #[test]
    fn roundtrip_preserves_core_state() {
        let mut memory = Memory::new();
        memory.runs = 7;
        memory.stage = 2;
        memory.best_comp = 0.75;
        memory.visits[3] = 11;
        memory.fallback[4] = 0.5;
        memory.cons[9] = 0.125;
        memory.day_g = -0.25;
        memory.hist.push((1, 8.0, 0.2, 0.4, 0.5, 0.1));
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("memory.txt");
        memory.save(path.to_str().unwrap()).unwrap();
        let parsed = Memory::load(path.to_str().unwrap()).unwrap().unwrap();
        assert_eq!(parsed.runs, 7);
        assert_eq!(parsed.stage, 2);
        assert_eq!(parsed.visits[3], 11);
        assert_eq!(parsed.fallback[4], 0.5);
        assert_eq!(parsed.cons[9], 0.125);
        assert_eq!(parsed.hist.len(), 1);
    }

    #[test]
    fn consolidation_prunes_small_values() {
        let mut memory = Memory::new();
        memory.fallback[0] = 0.01;
        memory.cons[0] = 0.001;
        memory.fallback[1] = 0.26;
        memory.cons[1] = 0.1236;
        memory.consolidate();
        assert_eq!(memory.fallback[0], 0.0);
        assert_eq!(memory.cons[0], 0.0);
        assert_eq!(memory.fallback[1], 0.3);
        assert_eq!(memory.cons[1], 0.124);
    }

    #[test]
    fn missing_file_is_not_an_error() {
        let result = Memory::load("/tmp/nexus-memory-that-does-not-exist").unwrap();
        assert!(result.is_none());
    }
}
