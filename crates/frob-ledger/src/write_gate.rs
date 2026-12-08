//! The writer gate: one advisory file lock that serialises the ledger writers sharing a ticket index.
//!
//! Compare-and-swap alone is correct but wasteful under contention: every loser re-reads the tree
//! and re-plans, and with enough writers the unluckiest never wins within its budget. Queueing
//! behind this lock first means the plan a writer makes is the plan it commits. The gate is an
//! optimisation only: a writer that cannot take it (an unsupported filesystem, a stuck holder)
//! falls back to the compare-and-swap loop, which stays the source of correctness.

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

use gob_path::Shown;

/// Held while one writer plans and commits; dropping it releases the lock.
#[derive(Debug)]
pub(crate) struct WriteGate {
    _file: File,
}

/// Where the gate for the index at `index_path` lives.
// frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
fn gate_path(index_path: &Path) -> PathBuf {
    let mut name = index_path.as_os_str().to_owned();
    name.push(".write.lock");
    PathBuf::from(name)
}

/// Open (creating) the gate file; read+write because Windows `LockFileEx` is denied on an append-only handle.
// frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
fn open_gate(path: &Path) -> std::io::Result<File> {
    File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(path)
}

impl WriteGate {
    /// Wait for the gate, polling with the re-plan backoff for at most [`crate::ledger::TIP_RETRIES`]
    /// polls; `None` when it could not be taken, in which case the caller proceeds ungated.
    // frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
    pub(crate) fn enter(index_path: &Path) -> Option<Self> {
        let path = gate_path(index_path);
        let file = match open_gate(&path) {
            Ok(f) => f,
            Err(e) => {
                tracing::debug!(gate = %Shown::of(&path), error = %e, "writer gate unavailable; relying on compare-and-swap");
                return None;
            }
        };
        for poll in 0..crate::ledger::TIP_RETRIES {
            match file.try_lock() {
                Ok(()) => return Some(Self { _file: file }),
                Err(TryLockError::WouldBlock) => {
                    std::thread::sleep(crate::ledger::tip_backoff(poll));
                }
                Err(TryLockError::Error(e)) => {
                    tracing::debug!(gate = %Shown::of(&path), error = %e, "writer gate cannot be locked; relying on compare-and-swap");
                    return None;
                }
            }
        }
        tracing::warn!(gate = %Shown::of(&path), "writer gate stayed held; proceeding without it");
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
    // frob:tests crates/frob-ledger/src/write_gate.rs::WriteGate.enter
    #[test]
    fn the_gate_is_exclusive_until_its_holder_drops_it() {
        let dir = tempfile::tempdir().expect("tempdir");
        let index = dir.path().join("tickets.db");
        let held = WriteGate::enter(&index).expect("first writer enters");
        let file = open_gate(&gate_path(&index)).expect("open");
        assert!(
            matches!(file.try_lock(), Err(TryLockError::WouldBlock)),
            "a second handle is kept out while the gate is held"
        );
        drop(held);
        assert!(file.try_lock().is_ok(), "released on drop");
    }

    // frob:ticket 01M9BVXF3H9J3KGKDS56PJZYQD
    // frob:tests crates/frob-ledger/src/write_gate.rs::gate_path
    #[test]
    fn the_gate_sits_beside_the_index() {
        let p = gate_path(Path::new("a/b/tickets.db"));
        assert_eq!(p, PathBuf::from("a/b/tickets.db.write.lock"));
    }
}
