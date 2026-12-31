//! Retry pauses: the doubling ceiling and the jittered draws under it, shared by every lock and compare-and-swap retry loop.

use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

use crate::SystemClock;

/// The doubling ceiling `base * 2^exponent`, capped at `cap`.
#[must_use]
pub fn ceiling(base: Duration, cap: Duration, exponent: u32) -> Duration {
    base.saturating_mul(1_u32 << exponent.min(16)).min(cap)
}

/// A uniform draw in `[0, ceiling)` (zero for a zero ceiling): full jitter, so racing writers de-synchronise.
///
/// `salt` and `attempt` are mixed with clock and per-process entropy; the draw is never reproducible.
#[must_use]
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
pub fn full_jitter(ceiling: Duration, attempt: u32, salt: &str) -> Duration {
    let nanos = u64::try_from(ceiling.as_nanos()).unwrap_or(u64::MAX).max(1);
    Duration::from_nanos(entropy_draw(attempt, salt) % nanos)
}

/// A 64-bit draw hashed from per-process random state, the clock, `attempt` and `salt`.
// frob:ticket 01MB6X5Q17BG9F6M2R8FCZ9KZD
fn entropy_draw(attempt: u32, salt: &str) -> u64 {
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(SystemClock::entropy_nanos());
    h.write_u32(attempt);
    h.write(salt.as_bytes());
    h.finish()
}

/// Half the ceiling fixed plus a full-jitter draw over the other half: a pause that never collapses to zero.
#[must_use]
pub fn equal_jitter(ceiling: Duration, attempt: u32, salt: &str) -> Duration {
    ceiling / 2 + full_jitter(ceiling / 2, attempt, salt)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    // frob:tests crates/gob-time/src/backoff.rs::ceiling
    #[test]
    fn the_ceiling_doubles_and_caps() {
        assert_eq!(ceiling(100 * MS, 1000 * MS, 0), 100 * MS);
        assert_eq!(ceiling(100 * MS, 1000 * MS, 2), 400 * MS);
        assert_eq!(ceiling(100 * MS, 1000 * MS, 40), 1000 * MS);
    }

    // frob:tests crates/gob-time/src/backoff.rs::full_jitter
    #[test]
    fn full_jitter_stays_under_the_ceiling() {
        for attempt in 0..50 {
            assert!(full_jitter(10 * MS, attempt, "s") < 10 * MS);
        }
        assert_eq!(full_jitter(Duration::ZERO, 1, "s"), Duration::ZERO);
    }

    // frob:tests crates/gob-time/src/backoff.rs::equal_jitter
    #[test]
    fn equal_jitter_keeps_the_fixed_half() {
        for attempt in 0..50 {
            let p = equal_jitter(10 * MS, attempt, "s");
            assert!(p >= 5 * MS && p < 10 * MS, "{p:?}");
        }
    }
}
