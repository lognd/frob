//! The one classification of transient filesystem errors, and the bounded retry that rides them out.
//!
//! On Windows a file another process holds open (a scanner, a reader mid-replace, a delete-pending
//! entry) refuses a rename or removal with a sharing violation, a lock violation or access denied.
//! None of these is a fact about the path: the same call succeeds a few milliseconds later. Every
//! caller that renames, removes or opens a contended file classifies with [`is_transient`] and
//! retries with [`retry_transient`], so no site decides it afresh.

// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1

use std::io;
use std::time::Duration;

/// Attempts a contended operation gets before its last error is returned.
pub const ATTEMPTS: u32 = 8;

/// `ERROR_ACCESS_DENIED`: a rename onto, or removal of, a file held open without delete sharing.
const ERROR_ACCESS_DENIED: i32 = 5;
/// `ERROR_SHARING_VIOLATION`: another handle denies the access requested.
const ERROR_SHARING_VIOLATION: i32 = 32;
/// `ERROR_LOCK_VIOLATION`: a byte-range lock covers the region.
const ERROR_LOCK_VIOLATION: i32 = 33;

/// Whether an error of `kind` with OS code `raw` is a transient contention error on a platform.
///
/// Pure so a test simulates the Windows codes on any host.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
#[must_use]
pub fn is_transient_code(kind: io::ErrorKind, raw: Option<i32>, windows: bool) -> bool {
    windows
        && (kind == io::ErrorKind::PermissionDenied
            || matches!(
                raw,
                Some(ERROR_ACCESS_DENIED | ERROR_SHARING_VIOLATION | ERROR_LOCK_VIOLATION)
            ))
}

/// Whether `e` is a transient contention error on this platform (always false off Windows).
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
#[must_use]
pub fn is_transient(e: &io::Error) -> bool {
    is_transient_code(e.kind(), e.raw_os_error(), cfg!(windows))
}

/// The pause before retry number `attempt` (1-based): 2, 4, 8, 16, 32 ms, then 32 ms.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
#[must_use]
pub fn backoff(attempt: u32) -> Duration {
    Duration::from_millis(1 << attempt.clamp(1, 5))
}

/// Run `op`, retrying while it fails with a transient error, at most `attempts` times in all.
///
/// `transient` classifies an error worth retrying. `pause` is slept between attempts (tests pass a zero pause). The last error is returned as it
/// is, so a persistent refusal still surfaces with its original kind.
///
/// # Errors
/// The error of the last attempt.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
pub fn retry_with<T>(
    transient: impl Fn(&io::Error) -> bool,
    attempts: u32,
    pause: impl Fn(u32) -> Duration,
    mut op: impl FnMut() -> io::Result<T>,
) -> io::Result<T> {
    let mut attempt = 1;
    loop {
        match op() {
            Err(e) if transient(&e) && attempt < attempts => {
                tracing::debug!(attempt, error = %e, "transient filesystem error; retrying");
                std::thread::sleep(pause(attempt));
                attempt += 1;
            }
            other => return other,
        }
    }
}

/// The pause before retry number `attempt` (1-based) of a slow operation: 50, 100, 200 ms, then 400 ms (about 2 s over [`ATTEMPTS`]).
// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
#[must_use]
pub fn backoff_patient(attempt: u32) -> Duration {
    Duration::from_millis(25 << attempt.clamp(1, 4))
}

/// Run `op` like [`retry_transient`] but with the patient backoff, for a tree removal a build tool may hold for about 2 s.
///
/// # Errors
/// The error of the last attempt.
// frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
pub fn retry_transient_patient<T>(op: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    retry_with(is_transient, ATTEMPTS, backoff_patient, op)
}

/// Run `op`, riding out a transient contention error with a short bounded backoff.
///
/// # Errors
/// The error of the last attempt.
// frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
pub fn retry_transient<T>(op: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    retry_with(is_transient, ATTEMPTS, backoff, op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use io::ErrorKind as K;

    /// The classifier as Windows would apply it, whatever host runs the test.
    fn as_windows(e: &io::Error) -> bool {
        is_transient_code(e.kind(), e.raw_os_error(), true)
    }

    // frob:tests crates/gob-fs/src/transient.rs::is_transient_code
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    #[test]
    fn windows_contention_codes_are_transient_and_other_errors_are_not() {
        assert!(is_transient_code(K::PermissionDenied, Some(5), true));
        assert!(is_transient_code(K::Other, Some(32), true));
        assert!(is_transient_code(K::Other, Some(33), true));
        assert!(!is_transient_code(K::NotFound, Some(2), true));
        assert!(!is_transient_code(K::InvalidInput, None, true));
        assert!(!is_transient_code(K::PermissionDenied, Some(13), false));
    }

    // frob:tests crates/gob-fs/src/transient.rs::backoff_patient
    // frob:ticket 01M9WH4FZN2YV5W3D7EQV3DSHF
    #[test]
    fn the_patient_backoff_totals_about_two_seconds() {
        let total: Duration = (1..ATTEMPTS).map(backoff_patient).sum();
        assert!(total >= Duration::from_millis(1500) && total <= Duration::from_millis(2500));
    }

    // frob:tests crates/gob-fs/src/transient.rs::retry_with
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_non_transient_error_is_returned_at_once() {
        let mut calls = 0;
        let r: io::Result<()> = retry_with(
            as_windows,
            5,
            |_| Duration::ZERO,
            || {
                calls += 1;
                Err(io::Error::new(K::NotFound, format!("attempt {calls}")))
            },
        );
        let e = r.unwrap_err();
        assert_eq!(e.kind(), K::NotFound);
        assert_eq!(e.to_string(), "attempt 1");
    }

    // frob:tests crates/gob-fs/src/transient.rs::retry_with
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    #[test]
    fn a_simulated_sharing_violation_is_retried_until_it_clears() {
        let mut calls = 0;
        let r = retry_with(
            as_windows,
            5,
            |_| Duration::ZERO,
            || {
                calls += 1;
                if calls < 3 {
                    Err(io::Error::from_raw_os_error(32))
                } else {
                    Ok(calls)
                }
            },
        );
        assert_eq!(r.unwrap(), 3);
    }

    // frob:tests crates/gob-fs/src/transient.rs::retry_with
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    #[test]
    fn a_persistent_access_denied_gives_up_after_the_attempt_budget() {
        let mut calls = 0;
        let r: io::Result<()> = retry_with(
            as_windows,
            4,
            |_| Duration::ZERO,
            || {
                calls += 1;
                Err(io::Error::new(
                    K::PermissionDenied,
                    format!("attempt {calls}"),
                ))
            },
        );
        let e = r.unwrap_err();
        assert_eq!(e.kind(), K::PermissionDenied);
        assert_eq!(e.to_string(), "attempt 4");
    }

    // frob:tests crates/gob-fs/src/transient.rs::backoff
    // frob:ticket 01M9G9P3AP344QAT3V49XXWFE1
    #[test]
    fn the_backoff_grows_then_holds() {
        assert_eq!(backoff(1), Duration::from_millis(2));
        assert_eq!(backoff(5), Duration::from_millis(32));
        assert_eq!(backoff(9), Duration::from_millis(32));
    }
}
