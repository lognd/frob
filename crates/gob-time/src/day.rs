//! [`Day`]: the one calendar-day type, UTC by contract.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Stamp;

/// A calendar day (`YYYY-MM-DD`) in UTC, the unit of targets, cycle bounds and release dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Day(jiff::civil::Date);

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Day {
    /// The UTC calendar day containing `at`.
    pub fn of(at: Stamp) -> Self {
        Self(at.timestamp().to_zoned(jiff::tz::TimeZone::UTC).date())
    }

    /// The UTC calendar day of Unix time `secs`, clamped into the calendar's range.
    pub fn from_unix(secs: i64) -> Self {
        Self::of(Stamp::from_unix(secs))
    }

    /// The day `year-month-day` of the proleptic Gregorian calendar; `None` when the month or day does
    /// not exist or the year is outside `0..=9999` (four digits, so day counts stay far from overflow).
    // frob:ticket 01M9PXTXEFHFCZK6JN1DTBC9FZ
    #[must_use]
    pub fn from_ymd(year: i64, month: i64, day: i64) -> Option<Self> {
        let small = |n: i64| i8::try_from(n).ok();
        let year = i16::try_from(year)
            .ok()
            .filter(|y| (0..=9999).contains(y))?;
        jiff::civil::Date::new(year, small(month)?, small(day)?)
            .ok()
            .map(Self)
    }

    /// Days since 1970-01-01 (negative before it), so two days subtract to an age in days.
    // frob:ticket 01M9PXTXEFHFCZK6JN1DTBC9FZ
    #[must_use]
    pub fn unix_days(self) -> i64 {
        self.days_since(Self(jiff::civil::date(1970, 1, 1)))
    }

    /// This day shifted by `days` (negative goes back); `Err` when the result leaves the calendar.
    ///
    /// # Errors
    ///
    /// A message when the shifted date is out of range.
    pub fn plus_days(self, days: i64) -> Result<Self, String> {
        let out_of_range = |e: jiff::Error| format!("{self} plus {days} days is out of range: {e}");
        let span = jiff::Span::new().try_days(days).map_err(out_of_range)?;
        self.0.checked_add(span).map(Self).map_err(out_of_range)
    }

    /// Whole days from `earlier` to this day (negative when `earlier` is later).
    pub fn days_since(self, earlier: Self) -> i64 {
        i64::from((self.0 - earlier.0).get_days())
    }
}

impl FromStr for Day {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        s.parse::<jiff::civil::Date>()
            .map(Self)
            .map_err(|e| format!("`{s}` is not a YYYY-MM-DD date: {e}"))
    }
}

impl Serialize for Day {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}
