//! Totals and velocity for the front door (`docs/design/shared/documentation.md section 11.3.1`).
//!
//! Everything here is a pure function of the ticket rows and the "as of" event: "now" is the
//! timestamp inside the newest event ULID, never the wall clock. A ticket's close time is its
//! `updated` stamp once it is terminal (the same rule `indexes/done/<month>.md` uses).
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7

use super::indexes::Row;
use crate::id::parse_ulid;

/// Weeks of history the velocity covers.
pub(super) const VELOCITY_WEEKS: i64 = 8;

/// Seconds in a week.
const WEEK_SECS: i64 = 604_800;

/// Open/done ticket and point totals of a set of rows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Tally {
    pub(super) open: usize,
    pub(super) open_points: u64,
    pub(super) done: usize,
    pub(super) done_points: u64,
    pub(super) blocked: usize,
}

fn points_of(r: &Row) -> u64 {
    r.front.points.map_or(0, |p| u64::from(p.get()))
}

/// Count `rows` into a [`Tally`].
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn tally(rows: &[&Row]) -> Tally {
    let mut t = Tally::default();
    for r in rows {
        if r.front.category.is_terminal() {
            t.done += 1;
            t.done_points += points_of(r);
        } else {
            t.open += 1;
            t.open_points += points_of(r);
            t.blocked += usize::from(!r.blockers.is_empty());
        }
    }
    t
}

/// Unix seconds of the newest event (the ledger's "now"), `None` for an empty ledger.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn now_secs(as_of: Option<&str>) -> Option<i64> {
    let ms = parse_ulid(as_of?)?.timestamp_ms();
    i64::try_from(ms / 1000).ok()
}

/// Points and tickets closed in the last [`VELOCITY_WEEKS`] weeks before `now`.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn recent_closed(rows: &[&Row], now: Option<i64>) -> (u64, usize) {
    let Some(now) = now else { return (0, 0) };
    let window = rows.iter().filter(|r| {
        let age = now - r.front.updated.unix();
        r.front.category.is_terminal() && (0..VELOCITY_WEEKS * WEEK_SECS).contains(&age)
    });
    window.fold((0, 0), |(p, n), r| (p + points_of(r), n + 1))
}

/// "12.5" style one-decimal figure of `total` spread over the velocity window.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn per_week(total: u64) -> String {
    let tenths = total * 10 / VELOCITY_WEEKS.unsigned_abs();
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Weeks to clear `open_points` at the recent velocity, or `n/a` without data.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn weeks_to_clear(open_points: u64, recent_points: u64) -> String {
    if recent_points == 0 || open_points == 0 {
        return "n/a".to_owned();
    }
    let tenths = open_points * 10 * VELOCITY_WEEKS.unsigned_abs() / recent_points;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Whole percent of `done` over `done + open`, `-` when both are zero.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn percent(t: &Tally) -> String {
    let total = t.done_points + t.open_points;
    (t.done_points * 100)
        .checked_div(total)
        .map_or_else(|| "-".to_owned(), |p| format!("{p}%"))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-ledger/src/gen/dashboard.rs::weeks_to_clear
    #[test]
    fn weeks_to_clear_is_na_without_velocity_and_scales_with_it() {
        assert_eq!(weeks_to_clear(40, 0), "n/a");
        assert_eq!(weeks_to_clear(0, 8), "n/a");
        // 16 points in 8 weeks is 2/week, so 40 open points take 20 weeks.
        assert_eq!(weeks_to_clear(40, 16), "20.0");
    }

    // frob:tests crates/frob-ledger/src/gen/dashboard.rs::per_week
    #[test]
    fn per_week_keeps_one_decimal() {
        assert_eq!(per_week(12), "1.5");
        assert_eq!(per_week(0), "0.0");
    }

    // frob:tests crates/frob-ledger/src/gen/dashboard.rs::now_secs
    #[test]
    fn now_is_the_event_timestamp_not_the_clock() {
        assert_eq!(now_secs(None), None);
        assert_eq!(now_secs(Some("not a ulid")), None);
        // 01ARZ3NDEK... decodes to a fixed instant, whatever today is.
        let a = now_secs(Some("01ARZ3NDEKTSV4RRFFQ69G5FAV"));
        assert_eq!(a, now_secs(Some("01ARZ3NDEKTSV4RRFFQ69G5FAV")));
        assert_eq!(a, Some(1_469_922_850));
    }
}
