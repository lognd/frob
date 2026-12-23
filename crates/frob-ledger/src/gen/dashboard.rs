//! Totals and velocity for the front door (`docs/design/shared/documentation.md section 11.3.1`).
//!
//! Everything here is a pure function of the ticket rows and the "as of" event: "now" is the
//! timestamp inside the newest event ULID, never the wall clock. A ticket's close time is the ULID
//! time of the last event that moved it to `done`; a done ticket with no such event has no known
//! close time and is left out of velocity.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7

use std::collections::BTreeMap;

use super::indexes::Row;
use crate::id::parse_ulid;
use crate::layout::EVENTS_DIR;
use crate::reindex::Tree;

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
    /// Done tickets whose close time is unknown.
    pub(super) unknown_date: usize,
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
            t.unknown_date += usize::from(r.closed.is_none());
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

/// Unix seconds of the last `to = "done"` transition of every ticket, from the event files of `tree`.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn close_times(tree: &Tree) -> BTreeMap<String, i64> {
    let prefix = format!("{EVENTS_DIR}/");
    let mut last: BTreeMap<&str, &str> = BTreeMap::new();
    for (path, bytes) in tree {
        let Some((ticket, file)) = path.strip_prefix(&prefix).and_then(|r| r.split_once('/'))
        else {
            continue;
        };
        let Some(event) = file.strip_suffix(".toml") else {
            continue;
        };
        if is_done_transition(bytes) && last.get(ticket).is_none_or(|e| *e < event) {
            last.insert(ticket, event);
        }
    }
    last.into_iter()
        .filter_map(|(t, e)| Some((t.to_owned(), now_secs(Some(e))?)))
        .collect()
}

/// True when the event file is a `transition` whose `to` is `done`.
// frob:ticket 01MAGHJP0293X049D36TJ8ACCK
fn is_done_transition(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    // Cheap necessary condition first: most events of a large ledger are not a done transition.
    if !text.contains("to = \"done\"") {
        return false;
    }
    text.lines().any(|l| l == "kind = \"transition\"") && text.lines().any(|l| l == "to = \"done\"")
}

/// `1 ticket`, `2 tickets`.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn count_of(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

/// `YYYY-MM` the ticket closed in: its close event, else its `updated` stamp.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn close_month(r: &Row) -> String {
    let stamp = r
        .closed
        .map_or(r.front.updated, crate::model::Stamp::from_unix);
    stamp.to_string().chars().take(7).collect()
}

/// Points and tickets closed in the last [`VELOCITY_WEEKS`] weeks before `now`.
// frob:ticket 01MAGAP3QAD634RB3JXJVQ8WP7
pub(super) fn recent_closed(rows: &[&Row], now: Option<i64>) -> (u64, usize) {
    let Some(now) = now else { return (0, 0) };
    let window = rows.iter().filter(|r| {
        let age = r.closed.map_or(-1, |c| now - c);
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

    // frob:tests crates/frob-ledger/src/gen/dashboard.rs::count_of
    #[test]
    fn count_of_pluralises() {
        assert_eq!(count_of(1, "open ticket"), "1 open ticket");
        assert_eq!(count_of(0, "open ticket"), "0 open tickets");
        assert_eq!(count_of(2, "open ticket"), "2 open tickets");
    }

    // frob:tests crates/frob-ledger/src/gen/dashboard.rs::close_times
    #[test]
    fn close_time_is_the_last_done_transition_event_not_the_update_stamp() {
        let mut tree = Tree::new();
        let ev = |kind: &str, to: &str| format!("kind = \"{kind}\"\nto = \"{to}\"\n").into_bytes();
        tree.insert(
            ".events/T1/01ARZ3NDEKTSV4RRFFQ69G5FAV.toml".into(),
            ev("transition", "done"),
        );
        tree.insert(
            ".events/T1/01BX5ZZKBKACTAV9WEVGEMMVRZ.toml".into(),
            ev("transition", "done"),
        );
        tree.insert(
            ".events/T1/01CX5ZZKBKACTAV9WEVGEMMVRZ.toml".into(),
            ev("comment", "done"),
        );
        tree.insert(
            ".events/T2/01ARZ3NDEKTSV4RRFFQ69G5FAV.toml".into(),
            ev("transition", "todo"),
        );
        let times = close_times(&tree);
        assert_eq!(times.len(), 1, "{times:?}");
        assert_eq!(
            times["T1"],
            now_secs(Some("01BX5ZZKBKACTAV9WEVGEMMVRZ")).expect("ulid")
        );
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
