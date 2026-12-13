//! Behaviour of the one clock, one zone crate (docs/design/time.md, D93).

use std::path::{Path, PathBuf};

use gob_time::{Clock, Day, FixedClock, Shown, Stamp, SystemClock};

/// 2026-10-05T00:06:00Z: the minute ~AAZFNR5 went red, and 17:06 on the previous day at UTC-07:00.
fn boundary() -> Stamp {
    "2026-10-05T00:06:00Z".parse().expect("stamp")
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp
#[test]
fn stamp_renders_utc_z_and_normalises_offsets() {
    assert_eq!(boundary().to_string(), "2026-10-05T00:06:00Z");
    let local: Stamp = "2026-10-04T17:06:00-07:00".parse().expect("stamp");
    assert_eq!(local, boundary());
    assert_eq!(local.to_string(), "2026-10-05T00:06:00Z");
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp
#[test]
fn stamp_rejects_text_and_round_trips_json() {
    assert!("yesterday".parse::<Stamp>().is_err());
    let json = serde_json::to_string(&boundary()).expect("json");
    assert_eq!(json, "\"2026-10-05T00:06:00Z\"");
    assert_eq!(
        serde_json::from_str::<Stamp>(&json).expect("back"),
        boundary()
    );
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp.to_system_time
#[test]
fn stamp_converts_to_system_time_on_both_sides_of_the_epoch() {
    let after = Stamp::from_unix(86_400).to_system_time();
    assert_eq!(
        after
            .duration_since(std::time::UNIX_EPOCH)
            .expect("after")
            .as_secs(),
        86_400
    );
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp.to_system_time
// frob:ticket 01M91GFXFZC53QXVGZ4KAEYJWP
#[test]
fn a_stamp_the_platform_clock_cannot_hold_converts_without_panicking() {
    let far_past = Stamp::from_unix(i64::MIN).to_system_time();
    assert!(far_past <= std::time::UNIX_EPOCH);
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp.to_system_time
#[test]
fn stamp_converts_to_system_time_before_the_epoch() {
    let before = Stamp::from_unix(-86_400).to_system_time();
    assert_eq!(
        std::time::UNIX_EPOCH
            .duration_since(before)
            .expect("before")
            .as_secs(),
        86_400
    );
}

// frob:tests crates/gob-time/src/day.rs::Day
#[test]
fn day_is_the_utc_day_whatever_offset_the_stamp_was_written_in() {
    assert_eq!(Day::of(boundary()).to_string(), "2026-10-05");
    let late: Stamp = "2026-10-04T23:59:59Z".parse().expect("stamp");
    assert_eq!(Day::of(late).to_string(), "2026-10-04");
    assert_eq!(Day::of(late.plus_seconds(1)).to_string(), "2026-10-05");
}

// frob:tests crates/gob-time/src/day.rs::Day
#[test]
fn day_shifts_and_counts_days() {
    let day: Day = "2026-10-05".parse().expect("day");
    assert_eq!(day.plus_days(-1).expect("shift").to_string(), "2026-10-04");
    assert!("2026-13-40".parse::<Day>().is_err());
    // frob:tests crates/gob-time/src/day.rs::days_since
    let later: Day = "2026-10-09".parse().expect("day");
    assert_eq!(later.days_since(day), 4);
    assert_eq!(day.days_since(later), -4);
}

// frob:ticket 01M9PXTXEFHFCZK6JN1DTBC9FZ
// frob:tests crates/gob-time/src/day.rs::from_ymd
#[test]
fn from_ymd_accepts_only_days_that_exist_in_years_0_to_9999() {
    assert_eq!(
        Day::from_ymd(2024, 2, 29).map(|d| d.to_string()).as_deref(),
        Some("2024-02-29")
    );
    assert!(Day::from_ymd(2023, 2, 29).is_none());
    assert!(Day::from_ymd(1900, 2, 29).is_none());
    assert!(Day::from_ymd(2000, 2, 29).is_some());
    assert!(Day::from_ymd(2024, 4, 31).is_none());
    assert!(Day::from_ymd(2024, 13, 1).is_none());
    assert!(Day::from_ymd(2024, 1, 0).is_none());
    assert!(Day::from_ymd(10_000, 1, 1).is_none());
    assert!(Day::from_ymd(-1, 1, 1).is_none());
    assert!(Day::from_ymd(i64::MAX, 1, 1).is_none());
    assert!(Day::from_ymd(2024, i64::MAX, 1).is_none());
}

// frob:ticket 01M9PXTXEFHFCZK6JN1DTBC9FZ
// frob:tests crates/gob-time/src/day.rs::unix_days
#[test]
fn unix_days_counts_from_the_epoch() {
    let at = |y, m, d| Day::from_ymd(y, m, d).map(Day::unix_days);
    assert_eq!(at(1970, 1, 1), Some(0));
    assert_eq!(at(1970, 3, 1), Some(59));
    assert_eq!(at(2000, 3, 1), Some(11_017));
    assert_eq!(at(1969, 12, 31), Some(-1));
}

// frob:tests crates/gob-time/src/clock.rs::FixedClock
// frob:tests crates/gob-time/src/clock.rs::Clock.now
#[test]
fn today_is_derived_from_the_same_snapshot_as_now() {
    let clock = FixedClock::new(boundary());
    assert_eq!(clock.now(), boundary());
    assert_eq!(clock.today(), Day::of(clock.now()));
    assert_eq!(clock.today().to_string(), "2026-10-05");
}

// frob:tests crates/gob-time/src/clock.rs::SystemClock.pin
#[test]
fn a_pinned_clock_gives_every_date_of_a_command_one_snapshot() {
    let pinned = SystemClock::pin();
    let (first_now, first_day) = (pinned.now(), pinned.today());
    while SystemClock.now() == first_now {
        std::hint::spin_loop();
    }
    assert_eq!(pinned.now(), first_now, "a pinned clock never advances");
    assert_eq!(pinned.today(), first_day);
    assert_eq!(first_day, Day::of(first_now));
}

// frob:tests crates/gob-time/src/shown.rs::Shown
#[test]
fn release_date_follows_the_utc_rule_not_the_local_zone() {
    // A release cut at 00:06 UTC while the local zone (UTC-07:00) is still on the previous day.
    let clock = FixedClock::new(boundary());
    assert_eq!(clock.today().to_string(), "2026-10-05");
    let shown = Shown::at_offset(clock.now(), -7 * 3600).to_string();
    assert_eq!(shown, "2026-10-04 17:06:00 -07:00");
    assert_ne!(&shown[..10], clock.today().to_string());
}

// frob:tests crates/gob-time/src/shown.rs::Shown.local
#[test]
fn local_display_renders_text_with_an_offset() {
    let text = Shown::local(boundary()).to_string();
    assert_eq!(text.len(), "2026-10-05 00:06:00 +00:00".len(), "{text}");
}

// frob:tests crates/gob-time/src/shown.rs::Shown.local_offset_secs
#[test]
fn local_offset_is_a_valid_whole_zone_offset() {
    let secs = Shown::local_offset_secs(boundary());
    assert!(secs.abs() <= 26 * 3600, "{secs}");
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

// frob:tests crates/gob-time/src/clock.rs::SystemClock
#[test]
fn clippy_confines_wall_clock_and_local_zone_reads_to_gob_time() {
    let root = workspace_root();
    let clippy = std::fs::read_to_string(root.join("clippy.toml")).expect("clippy.toml");
    let banned = [
        "std::time::SystemTime::now",
        "std::time::SystemTime::elapsed",
        "jiff::Timestamp::now",
        "jiff::Zoned::now",
        "jiff::tz::TimeZone::system",
        "jiff::tz::TimeZone::try_system",
    ];
    for path in banned {
        assert!(
            clippy.contains(&format!("path = \"{path}\"")),
            "clippy.toml must disallow {path}"
        );
    }
    assert!(
        !clippy.contains("path = \"std::time::Instant"),
        "Instant (elapsed time) stays allowed"
    );
}

// frob:tests crates/gob-time/src/clock.rs::SystemClock
#[test]
fn disallowed_methods_lint_is_an_error() {
    let root = workspace_root();
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("Cargo.toml");
    assert!(
        manifest.contains("disallowed_methods = \"deny\""),
        "the lint must be an error, not a warning"
    );
}

// frob:tests crates/gob-time/src/clock.rs::SystemClock
#[test]
fn no_source_outside_gob_time_reads_the_wall_clock() {
    let root = workspace_root();
    // The lint cannot see a crate that is not compiled for this target: scan every source too.
    let needles = [
        "SystemTime::now(",
        "Timestamp::now(",
        "Zoned::now(",
        "TimeZone::system(",
        "TimeZone::try_system(",
    ];
    let mut files = Vec::new();
    rust_files(&root.join("crates"), &mut files);
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in files {
        if file.starts_with(own) {
            continue;
        }
        let text = std::fs::read_to_string(&file).expect("read");
        for needle in needles {
            assert!(
                !text.contains(needle),
                "{} reads the wall clock or local zone ({needle}); take a gob_time::Clock",
                gob_path::Shown::with_home(&file, None)
            );
        }
    }
}

// frob:tests crates/gob-time/src/clock.rs::SystemClock
#[test]
fn wall_rs_carries_exactly_one_reasoned_allow() {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    let wall = std::fs::read_to_string(own.join("src/wall.rs")).expect("wall.rs");
    assert_eq!(
        wall.matches("#![allow(").count(),
        1,
        "gob-time carries exactly one allow, with a reason"
    );
    assert!(wall.contains("reason ="));
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp.precise
#[test]
fn frob_lock_ack_text_round_trips_byte_identically() {
    // acked_at values captured from the frob.lock of experimental before this migration.
    let fixture = include_str!("../fixtures/lock_acked_at.txt");
    let mut seen = 0;
    for line in fixture.lines().filter(|l| !l.is_empty()) {
        let stamp: Stamp = line.parse().expect("ack stamp");
        assert_eq!(
            stamp.precise(),
            line,
            "ack text keeps its sub-second digits"
        );
        seen += 1;
    }
    assert!(seen >= 2, "fixture holds real acks");
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp.seconds
#[test]
fn whole_second_text_drops_the_fraction_and_seconds_truncates() {
    let s: Stamp = "2026-10-03T23:11:28.931959538Z".parse().expect("stamp");
    assert_eq!(s.to_string(), "2026-10-03T23:11:28Z");
    assert_eq!(s.seconds().precise(), "2026-10-03T23:11:28Z");
    assert!(s > s.seconds());
}

// frob:tests crates/gob-time/src/stamp.rs::from_unix
// frob:tests crates/gob-time/src/stamp.rs::plus_seconds
#[test]
fn a_far_future_shift_saturates_instead_of_wrapping_to_the_epoch() {
    let far = boundary().plus_seconds(i64::MAX);
    assert!(far > boundary(), "{far}");
    assert_eq!(far, Stamp::from_unix(i64::MAX));
    assert!(Stamp::from_unix(i64::MIN) < Stamp::from_unix(0));
}

// frob:tests crates/gob-time/src/day.rs::plus_days
#[test]
fn a_huge_day_shift_is_an_error_not_a_panic() {
    let day: Day = "2026-10-05".parse().expect("day");
    assert!(day.plus_days(i64::MAX).is_err());
    assert!(day.plus_days(i64::MIN).is_err());
    assert!(day.plus_days(10_000_000).is_err());
}

// frob:tests crates/gob-time/src/shown.rs::Shown.at_offset
// frob:ticket 01M91R3DP6EG5C3Z2N8ZF6KD2D
#[test]
fn an_out_of_range_offset_is_marked_not_silently_utc() {
    let text = Shown::at_offset(boundary(), i32::MAX).to_string();
    assert_eq!(
        text,
        format!(
            "2026-10-05 00:06:00 +00:00 (offset {}s out of range)",
            i32::MAX
        )
    );
}

// frob:tests crates/gob-time/src/stamp.rs::Stamp
// frob:ticket 01M91R3DP6EG5C3Z2N8ZF6KD2D
#[test]
fn serde_text_is_whole_seconds_by_design_and_precise_keeps_the_fraction() {
    let fine: Stamp = "2026-10-05T00:06:00.25Z".parse().expect("stamp");
    assert_eq!(
        serde_json::to_string(&fine).expect("json"),
        "\"2026-10-05T00:06:00Z\""
    );
    assert_eq!(fine.precise(), "2026-10-05T00:06:00.25Z");
}
