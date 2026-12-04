//! The throttle stamp and last-pass record under `<git common dir>/frob/gc.json`.
// frob:ticket 01M424QEMYGC9VZZYX9BZXZK29

use gob_path::Shown;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Disk used by one category of collectable data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Usage {
    /// Category: `build`, `worktrees`, `caches`, `artifacts`, `land-base`.
    pub category: String,
    /// Bytes in use after the pass.
    pub bytes: u64,
}

/// What the last pass did, persisted so the next verb can throttle and `doctor` can report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Stamp {
    /// Unix seconds when the last pass finished (0 when none ran).
    pub last_run_unix: i64,
    /// Bytes the last pass reclaimed.
    pub last_reclaimed_bytes: u64,
    /// Bytes reclaimed over all passes.
    pub total_reclaimed_bytes: u64,
    /// Number of passes so far.
    pub passes: u64,
    /// Usage per category after the last pass.
    pub usage: Vec<Usage>,
}

impl Stamp {
    /// True when no pass ran within `interval_secs` before `now_unix`.
    ///
    /// A stamp from the future (clock skew, a corrupt file) is due too: trusting it would suppress every pass until the clock caught up.
    pub fn due(&self, now_unix: i64, interval_secs: u64) -> bool {
        let interval = i64::try_from(interval_secs).unwrap_or(i64::MAX);
        self.last_run_unix == 0
            || self.last_run_unix > now_unix
            || now_unix.saturating_sub(self.last_run_unix) >= interval
    }
}

/// Where the stamp of the repository with this common dir lives.
pub fn path(common_dir: &Path) -> PathBuf {
    common_dir.join("frob").join("gc.json")
}

/// Read the stamp; a missing or unreadable one is the empty stamp (so a pass is due).
pub fn load(common_dir: &Path) -> Stamp {
    let p = path(common_dir);
    match std::fs::read_to_string(&p) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
            tracing::warn!(path = %Shown::of(&p), error = %e, "gc stamp unreadable; treating as absent");
            Stamp::default()
        }),
        Err(_) => Stamp::default(),
    }
}

/// Write the stamp atomically (temporary file, then rename).
///
/// # Errors
///
/// The OS error text when the directory or file cannot be written.
pub fn save(common_dir: &Path, stamp: &Stamp) -> Result<(), String> {
    let p = path(common_dir);
    let dir = p.parent().unwrap_or(common_dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", Shown::of(dir)))?;
    let json = serde_json::to_string_pretty(stamp).map_err(|e| e.to_string())?;
    gob_fs::write_atomic(&p, json.as_bytes()).map_err(|e| format!("{}: {e}", Shown::of(&p)))?;
    tracing::debug!(path = %Shown::of(&p), "gc stamp saved");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-worktree/src/gc/stamp.rs::Stamp.due
    #[test]
    fn a_stamp_from_the_future_is_due_and_a_recent_one_is_not() {
        let at = |last_run_unix| Stamp {
            last_run_unix,
            ..Stamp::default()
        };
        assert!(at(0).due(1_000, 600));
        assert!(!at(900).due(1_000, 600));
        assert!(at(300).due(1_000, 600));
        assert!(at(5_000).due(1_000, 600));
    }
}
