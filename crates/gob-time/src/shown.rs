//! [`Shown`]: render-only local time; the only conversion to the user's zone.

use std::fmt;

use crate::Stamp;

/// A [`Stamp`] displayed in a local zone; it only produces text and never converts back to data.
#[derive(Debug, Clone, Copy)]
pub struct Shown {
    at: Stamp,
    /// A fixed offset in seconds east of UTC, or `None` for the machine's zone.
    offset: Option<i32>,
}

impl Shown {
    /// `at` in the machine's local zone, for the rendering layer only.
    pub fn local(at: Stamp) -> Self {
        Self { at, offset: None }
    }

    /// `at` at a fixed offset east of UTC in seconds; deterministic, for tests and fixed-zone output.
    ///
    /// An offset outside the range a zone can hold (about +-26 hours) is not hidden: the text
    /// shows the instant in UTC followed by `(offset <n>s out of range)`.
    // frob:ticket 01M91R3DP6EG5C3Z2N8ZF6KD2D
    pub fn at_offset(at: Stamp, seconds_east: i32) -> Self {
        Self {
            at,
            offset: Some(seconds_east),
        }
    }

    /// The machine's local-zone offset from UTC at `at`, in seconds east; for day-boundary arithmetic, never rendering.
    #[must_use]
    pub fn local_offset_secs(at: Stamp) -> i64 {
        let tz = crate::wall::local_zone();
        i64::from(tz.to_offset(at.timestamp()).seconds())
    }
}

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (tz, marker) = match self.offset {
            Some(secs) => match jiff::tz::Offset::from_seconds(secs) {
                Ok(o) => (jiff::tz::TimeZone::fixed(o), String::new()),
                Err(_) => (
                    jiff::tz::TimeZone::UTC,
                    format!(" (offset {secs}s out of range)"),
                ),
            },
            None => (crate::wall::local_zone(), String::new()),
        };
        let zoned = self.at.timestamp().to_zoned(tz);
        write!(f, "{}{marker}", zoned.strftime("%Y-%m-%d %H:%M:%S %:z"))
    }
}
