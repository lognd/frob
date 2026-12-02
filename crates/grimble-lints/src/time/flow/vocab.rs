//! The per-language callee vocabulary of the clock-read pass.

use super::Zone;

/// Python callees (import-resolved) that read the clock in the local zone or without one.
pub(super) const PY_NAIVE_READS: &[(&str, Zone)] = &[
    ("datetime.datetime.utcnow", Zone::Utc),
    ("datetime.utcnow", Zone::Utc),
    ("datetime.datetime.today", Zone::Local),
    ("datetime.today", Zone::Local),
    ("datetime.date.today", Zone::Local),
    ("date.today", Zone::Local),
    ("time.localtime", Zone::Local),
];
/// Python callees that read the clock and are naive only without a `tz` argument.
pub(super) const PY_NOW: &[&str] = &["datetime.datetime.now", "datetime.now"];
/// Python naive constructors from a value: `(callee, tz position, tz keyword, zone when naive)`.
pub(super) const PY_FROM: &[(&str, usize, &str, Zone)] = &[
    ("datetime.datetime.fromtimestamp", 1, "tz", Zone::Local),
    ("datetime.fromtimestamp", 1, "tz", Zone::Local),
    (
        "datetime.datetime.utcfromtimestamp",
        usize::MAX,
        "",
        Zone::Utc,
    ),
    ("datetime.utcfromtimestamp", usize::MAX, "", Zone::Utc),
    ("datetime.datetime", 7, "tzinfo", Zone::Unknown),
    ("datetime", 7, "tzinfo", Zone::Unknown),
];
/// Python parse callees: naive unless the format names `%z`.
pub(super) const PY_PARSE: &[&str] = &["datetime.datetime.strptime", "datetime.strptime"];
/// Python methods that move a value into a named zone (when given an argument).
pub(super) const PY_CONVERT: &[&str] = &["astimezone", "timestamp"];
/// Python callee names that only display their arguments.
pub(super) const PY_DISPLAY: &[&str] = &[
    "print",
    "pprint",
    "echo",
    "debug",
    "info",
    "warning",
    "warn",
    "error",
    "exception",
    "critical",
    "fatal",
    "log",
];
/// Python callees whose result carries the argument's value on (still the same instant).
pub(super) const PY_PASS: &[&str] = &["str", "repr", "format", "int", "float"];

/// Rust `(type, function)` pairs that read the clock in the local zone.
pub(super) const RUST_LOCAL_READS: &[(&str, &str)] = &[
    ("Local", "now"),
    ("Local", "today"),
    ("Zoned", "now"),
    ("OffsetDateTime", "now_local"),
];
/// Rust `(type, function)` pairs that build an aware value.
pub(super) const RUST_AWARE: &[(&str, &str)] = &[
    ("Utc", "now"),
    ("Local", "now"),
    ("Zoned", "now"),
    ("DateTime", "parse_from_rfc3339"),
    ("DateTime", "parse_from_rfc2822"),
    ("DateTime", "parse_from_str"),
];
/// Rust `(type, function)` pairs that build a naive value of no known zone.
pub(super) const RUST_NAIVE: &[(&str, &str)] = &[
    ("NaiveDateTime", "parse_from_str"),
    ("NaiveDateTime", "from_timestamp"),
    ("NaiveDateTime", "from_timestamp_opt"),
    ("NaiveDateTime", "from_timestamp_millis"),
    ("NaiveDateTime", "new"),
];
/// Rust methods that move a clock value into a fixed instant or zone.
pub(super) const RUST_CONVERT: &[&str] = &[
    "with_timezone",
    "to_utc",
    "timestamp",
    "timestamp_millis",
    "timestamp_micros",
    "timestamp_nanos_opt",
    "naive_utc",
    "and_utc",
    "in_tz",
    "intz",
    "with_time_zone",
];
/// Rust methods that give the value back unchanged inside a `Result` or `Option`.
pub(super) const RUST_UNWRAP: &[&str] =
    &["unwrap", "expect", "unwrap_or_default", "unwrap_or_else"];
/// Rust display macros: their arguments are shown, not kept.
pub(super) const RUST_DISPLAY: &[&str] = &[
    "println",
    "print",
    "eprintln",
    "eprint",
    "debug",
    "info",
    "warn",
    "error",
    "trace",
    "log",
    "dbg",
    "assert_eq",
    "assert_ne",
];
/// Rust macros whose result carries the argument's text on.
pub(super) const RUST_PASS: &[&str] = &["format", "format_args"];
/// Rust constructors that wrap a value without changing it.
pub(super) const RUST_WRAP: &[&str] = &["Some", "Ok", "Box::new", "Arc::new", "Rc::new"];
