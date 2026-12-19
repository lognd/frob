//! A process-wide registry of the children this process is running right now.
// frob:ticket 01MA5508ATAGFPBCYW8558FC21

use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

/// One child a [`crate::Runner`] has spawned and not yet reaped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningChild {
    /// What it runs: the program label, plus the first argument (`grimble graph`, `cargo test`).
    pub name: String,
    /// The child's process id.
    pub pid: u32,
    /// When it was spawned.
    pub started: Instant,
}

impl RunningChild {
    /// How long it has been running.
    #[must_use]
    pub fn age(&self) -> Duration {
        self.started.elapsed()
    }
}

static RUNNING: Mutex<Vec<RunningChild>> = Mutex::new(Vec::new());

/// The children currently running under any [`crate::Runner`] of this process, oldest first.
#[must_use]
pub fn running_children() -> Vec<RunningChild> {
    RUNNING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Registers a child for as long as it lives; unregisters on drop.
#[derive(Debug)]
pub(crate) struct RunningGuard(u32);

impl RunningGuard {
    pub(crate) fn new(label: &str, args: &[String], pid: u32) -> Self {
        let name = match args.first() {
            Some(a) if !a.starts_with('-') => format!("{label} {a}"),
            _ => label.to_owned(),
        };
        let started = Instant::now();
        RUNNING
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(RunningChild { name, pid, started });
        Self(pid)
    }
}

impl Drop for RunningGuard {
    fn drop(&mut self) {
        RUNNING
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|c| c.pid != self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA5508ATAGFPBCYW8558FC21
    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn a_registered_child_is_listed_with_its_first_argument() {
        let guard = RunningGuard::new(
            "grimble",
            &["graph".to_owned(), "--json".to_owned()],
            4_000_001,
        );
        let flag = RunningGuard::new("cargo", &["--version".to_owned()], 4_000_002);
        let seen = running_children();
        assert!(
            seen.iter()
                .any(|c| c.pid == 4_000_001 && c.name == "grimble graph")
        );
        assert!(seen.iter().any(|c| c.pid == 4_000_002 && c.name == "cargo"));
        drop((guard, flag));
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    #[test]
    fn a_dropped_child_is_no_longer_listed() {
        drop(RunningGuard::new(
            "grimble",
            &["graph".to_owned()],
            4_000_003,
        ));
        assert!(running_children().iter().all(|c| c.pid != 4_000_003));
    }
}
