use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const FILE: &str = "eva_activity.txt";

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

pub fn touch(runs_dir: &Path) {
    let _ = fs::create_dir_all(runs_dir);
    let _ = fs::write(runs_dir.join(FILE), now().to_string());
}

pub fn age_secs(runs_dir: &Path) -> Option<u64> {
    let stamp: u64 = fs::read_to_string(runs_dir.join(FILE))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    now().checked_sub(stamp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_creates_readable_activity_stamp() {
        let directory = tempfile::tempdir().unwrap();
        assert!(age_secs(directory.path()).is_none());
        touch(directory.path());
        assert!(directory.path().join(FILE).exists());
        assert!(age_secs(directory.path()).is_some());
    }
}
