//! DRIFT008: how long a stale lock row has been stale, against the class's `warn_after` and
//! `error_after` (docs/design/shared/drift-lock-v2.md 3.5, slice DL7).

use gob_rules::{RuleDecl, Severity};

use crate::eval::Raw;
use crate::inputs::Inputs;
use crate::rules::drift008::Drift008;
use crate::stale::{StaleItem, stale_items};

/// What an age ladder makes of a stale row: nothing, a warning (`Unresolved`) or an error.
fn rung(age: u64, warn: Option<u64>, error: Option<u64>) -> Option<Severity> {
    if error.is_some_and(|e| age >= e) {
        Some(Severity::Error)
    } else if warn.is_some_and(|w| age >= w) {
        Some(Severity::Unresolved)
    } else {
        None
    }
}

/// Where a stale row stands on its class's age ladder.
pub(crate) struct Standing {
    /// The severity the ladder gives the row.
    pub severity: Severity,
    /// Seconds since the row was acked.
    pub age_secs: u64,
    /// When the row was acked.
    pub acked_at: String,
}

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
/// The rung a stale item stands on, or `None` when its class has no ladder, the row or the clock is
/// unreadable, or the row is younger than the first rung. The one place the ladder is judged:
/// DRIFT008 and `frob stale` both read it.
pub(crate) fn standing(inputs: &Inputs, item: &StaleItem, now: &str) -> Option<Standing> {
    let policy = inputs.drift.as_ref().ok()?;
    let now = now.parse::<jiff::Timestamp>().ok()?;
    let setting = policy
        .class(&item.class)
        .filter(|_| policy.configured.contains(&crate::tier::class_of(&item.id)))?;
    let row = inputs.lock.entries.get(&item.id)?;
    let acked = row.acked_at.parse::<jiff::Timestamp>().ok()?;
    let age_secs = u64::try_from(now.as_second() - acked.as_second()).unwrap_or(0);
    let mut severity = rung(age_secs, setting.warn_after_secs, setting.error_after_secs)?;
    if setting.severity == gob_config::DriftSeverity::Warn {
        severity = Severity::Unresolved;
    }
    Some(Standing {
        severity,
        age_secs,
        acked_at: row.acked_at.clone(),
    })
}

// frob:ticket 01MA2Z3F7WRWH2M1699JHKQCT0
/// DRIFT008: a stale row of a class with `warn_after` or `error_after` that has been stale longer.
///
/// Age is `now - acked_at` of the row. It only escalates a row DRIFT001 already reports and never
/// makes one pass; a `warn` class stays at `Unresolved` (the rule system has no warning level).
pub(crate) fn drift008(inputs: &Inputs) -> Vec<Raw> {
    let mut out = Vec::new();
    for item in stale_items(inputs, &inputs.now) {
        let Some(st) = standing(inputs, &item, &inputs.now) else {
            continue;
        };
        let mut raw = Raw::new(
            Drift008::DEF,
            None,
            format!(
                "`{id}` (class {class}) has been stale for {days} days since it was acked at {at}; read it and run `{cmd}` (the age never clears it, only an ack does)",
                id = item.id,
                class = item.class,
                days = st.age_secs / 86_400,
                at = st.acked_at,
                cmd = item.ack_command,
            ),
            &item.id,
        );
        raw.severity = st.severity;
        out.push(raw);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-ack/src/age.rs::rung
    #[test]
    fn the_ladder_climbs_with_age() {
        assert_eq!(rung(5, Some(10), Some(20)), None);
        assert_eq!(rung(10, Some(10), Some(20)), Some(Severity::Unresolved));
        assert_eq!(rung(20, Some(10), Some(20)), Some(Severity::Error));
        assert_eq!(rung(99, None, None), None);
        assert_eq!(rung(99, None, Some(20)), Some(Severity::Error));
    }
}
