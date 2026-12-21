//! A fixed pool of persistent cargo target directories ("slots") for builders (docs/design/shared/throughput.md a3).
// frob:ticket 01MA6VJJBAC2PSPPKKQAERHPJW
//!
//! A builder that starts every ticket on a fresh target directory recompiles the workspace each
//! time. With `[worktree] target_slots = N` (N above zero) [`crate::shared_target`] hands each
//! checkout one of N directories under `<git common dir>/frob/target-slots/<toolchain>/slot-K`.
//! The same checkout always gets the same slot back, and a new checkout takes over a slot whose
//! owner is gone, so the artifacts stay warm across tickets. A slot is never shared by two live
//! checkouts (cargo's build lock would serialize them), and when every slot is held the caller
//! falls back to the single shared target. [`sweep`] removes slots past the pool size and slots
//! whose owner is gone and which nobody has used for `target_slot_stale_days`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Directory (under `<common>/frob/`) holding the slot pool, one subdirectory per toolchain.
pub const SLOTS_DIR: &str = "target-slots";

/// Prefix of a slot directory name; the slot number follows.
const SLOT_PREFIX: &str = "slot-";

/// Suffix of the file beside a slot directory that names the checkout holding it.
const OWNER_SUFFIX: &str = ".owner";

/// The slot pool for `toolchain` under the absolute git `common` dir.
// frob:ticket 01MA6VJJBAC2PSPPKKQAERHPJW
#[must_use]
pub fn pool_dir(common: &Path, toolchain: &str) -> PathBuf {
    common.join("frob").join(SLOTS_DIR).join(toolchain)
}

/// The target directory of slot `k` in `pool`.
fn slot_dir(pool: &Path, k: u32) -> PathBuf {
    pool.join(format!("{SLOT_PREFIX}{k}"))
}

/// The owner file of slot `k` in `pool`.
fn owner_file(pool: &Path, k: u32) -> PathBuf {
    pool.join(format!("{SLOT_PREFIX}{k}{OWNER_SUFFIX}"))
}

/// The checkout named in the owner file of slot `k`, if any.
fn owner_of(pool: &Path, k: u32) -> Option<String> {
    let text = fs::read_to_string(owner_file(pool, k)).ok()?;
    let first = text.lines().next()?.trim();
    (!first.is_empty()).then(|| first.to_owned())
}

/// Whether the checkout recorded as `owner` still exists on disk.
fn owner_alive(owner: &str) -> bool {
    Path::new(owner).is_dir()
}

/// Record `owner` as the holder of slot `k`, replacing any record; `false` when it could not be written.
fn write_owner(pool: &Path, k: u32, owner: &str) -> bool {
    fs::write(owner_file(pool, k), format!("{owner}\n")).is_ok()
}

/// Claim a slot of `pool` (at most `size` of them) for the checkout `owner`; `None` when all are held.
///
/// The slot `owner` already holds comes first, then the lowest slot with no live holder.
// frob:ticket 01MA6VJJBAC2PSPPKKQAERHPJW
pub fn claim(pool: &Path, owner: &str, size: u32) -> Option<PathBuf> {
    fs::create_dir_all(pool).ok()?;
    let mine = (0..size).find(|k| owner_of(pool, *k).as_deref() == Some(owner));
    let k = mine.or_else(|| (0..size).find(|k| free(pool, *k)))?;
    fs::create_dir_all(slot_dir(pool, k)).ok()?;
    write_owner(pool, k, owner).then(|| slot_dir(pool, k))
}

/// Whether slot `k` has no holder, or only one whose checkout is gone.
fn free(pool: &Path, k: u32) -> bool {
    owner_of(pool, k).is_none_or(|o| !owner_alive(&o))
}

/// The slot number in a directory entry name like `slot-3` or `slot-3.owner`.
fn slot_number(name: &str) -> Option<u32> {
    let rest = name.strip_prefix(SLOT_PREFIX)?;
    rest.strip_suffix(OWNER_SUFFIX).unwrap_or(rest).parse().ok()
}

/// Seconds since `path` was last written; `None` when unreadable.
fn idle(path: &Path, now: SystemTime) -> Option<Duration> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    Some(now.duration_since(modified).unwrap_or_default())
}

/// Remove the slot `k` of `pool` (directory and owner file); returns whether the directory is gone.
// frob:ticket 01MACYZ5YJ4PWD5F5F3967PB8K
fn remove_slot(pool: &Path, k: u32) -> bool {
    // A missing or locked owner file only leaves a stale marker; the directory removal below decides success.
    if let Err(e) = fs::remove_file(owner_file(pool, k)) {
        tracing::debug!(error = %e, slot = k, "slot owner file not removed");
    }
    let dir = slot_dir(pool, k);
    !dir.exists() || fs::remove_dir_all(&dir).is_ok()
}

/// Remove stale slots of `pool`: those numbered `size` or above, and those whose owner is gone
/// and which were idle for at least `stale`. Returns the slot numbers removed.
// frob:ticket 01MACYZ5YJ4PWD5F5F3967PB8K
pub fn sweep(pool: &Path, size: u32, stale: Duration, now: SystemTime) -> Vec<u32> {
    let Ok(entries) = gob_fs::dir_entries(pool) else {
        return Vec::new();
    };
    let mut numbers: Vec<u32> = entries
        .into_iter()
        .filter_map(|e| slot_number(&crate::pathtext::name_text(&e.file_name())))
        .collect();
    numbers.sort_unstable();
    numbers.dedup();
    numbers
        .into_iter()
        .filter(|k| {
            let abandoned =
                free(pool, *k) && idle(&owner_file(pool, *k), now).is_none_or(|age| age >= stale);
            (*k >= size || abandoned) && remove_slot(pool, *k)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> SystemTime {
        gob_time::Clock::now(&gob_time::SystemClock).to_system_time()
    }

    fn pool() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().expect("tmp");
        let pool = pool_dir(tmp.path(), "stable");
        (tmp, pool)
    }

    fn live_owner(tmp: &tempfile::TempDir, name: &str) -> String {
        let dir = tmp.path().join(name);
        fs::create_dir_all(&dir).expect("dir");
        crate::pathtext::text(&dir)
    }

    // frob:tests crates/frob-worktree/src/target_slots.rs::claim
    #[test]
    fn the_same_checkout_gets_its_slot_back_and_keeps_its_artifacts() {
        let (tmp, pool) = pool();
        let a = live_owner(&tmp, "a");
        let first = claim(&pool, &a, 2).expect("slot");
        fs::write(first.join("warm.rlib"), "x").expect("artifact");
        let again = claim(&pool, &a, 2).expect("slot");
        assert_eq!(first, again);
        assert!(again.join("warm.rlib").is_file());
    }

    // frob:tests crates/frob-worktree/src/target_slots.rs::claim
    #[test]
    fn live_checkouts_get_distinct_slots_and_a_full_pool_refuses() {
        let (tmp, pool) = pool();
        let (a, b, c) = (
            live_owner(&tmp, "a"),
            live_owner(&tmp, "b"),
            live_owner(&tmp, "c"),
        );
        let sa = claim(&pool, &a, 2).expect("a");
        let sb = claim(&pool, &b, 2).expect("b");
        assert_ne!(sa, sb);
        assert_eq!(claim(&pool, &c, 2), None);
    }

    // frob:tests crates/frob-worktree/src/target_slots.rs::claim
    #[test]
    fn a_new_checkout_takes_over_a_slot_whose_owner_is_gone_warm() {
        let (tmp, pool) = pool();
        let gone = crate::pathtext::text(&tmp.path().join("gone"));
        let old = claim(&pool, &gone, 1).expect("slot");
        fs::write(old.join("warm.rlib"), "x").expect("artifact");
        let b = live_owner(&tmp, "b");
        let next = claim(&pool, &b, 1).expect("takeover");
        assert_eq!(old, next);
        assert!(next.join("warm.rlib").is_file());
    }

    // frob:tests crates/frob-worktree/src/target_slots.rs::sweep
    #[test]
    fn sweep_removes_oversized_and_abandoned_slots_only() {
        let (tmp, pool) = pool();
        let (a, b) = (live_owner(&tmp, "a"), live_owner(&tmp, "b"));
        let gone = crate::pathtext::text(&tmp.path().join("gone"));
        claim(&pool, &a, 3).expect("0");
        claim(&pool, &b, 3).expect("1");
        let abandoned = claim(&pool, &gone, 3).expect("2");
        let later = now() + Duration::from_hours(240);
        let week = Duration::from_hours(168);
        assert_eq!(sweep(&pool, 3, week, now()), Vec::<u32>::new());
        assert_eq!(sweep(&pool, 3, week, later), vec![2]);
        assert!(!abandoned.exists());
        assert_eq!(sweep(&pool, 1, week, now()), vec![1]);
        assert!(slot_dir(&pool, 0).is_dir());
    }
}
