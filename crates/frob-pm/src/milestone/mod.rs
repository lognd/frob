//! Milestone rules the verbs share: semver versions, `new` idempotency and did-you-mean.
//!
//! Pure functions over folded [`Milestone`]s so the CLI layer only maps their
//! typed [`MilestoneError`] to a refusal; nothing here touches the ledger.

pub mod criteria;

use crate::model::{Day, Milestone};

/// A milestone request that cannot be honoured, each with the fix the caller needs.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MilestoneError {
    /// The version is not a valid semantic version.
    #[error("`{input}` is not a semantic version: {reason}")]
    BadVersion {
        /// The version as given.
        input: String,
        /// What is wrong with it.
        reason: &'static str,
    },
    /// A milestone with this version exists with different fields.
    #[error("milestone `{version}` already exists with different {}", fields.join(", "))]
    Conflict {
        /// The shared version.
        version: String,
        /// Names of the fields that differ (`goal`, `target`, `criteria`).
        fields: Vec<&'static str>,
    },
    /// No milestone has this version.
    #[error("no milestone has version `{input}`")]
    UnknownVersion {
        /// The version as given.
        input: String,
        /// Existing versions closest to the input, best first.
        suggestions: Vec<String>,
    },
}

/// Validate `input` as a semantic version (semver.org 2.0.0) and return it unchanged.
///
/// # Errors
///
/// [`MilestoneError::BadVersion`] naming the first rule it breaks.
// frob:ticket 01M9XHXFYTRX0F035RFQ1PMBRT
pub fn validate_semver(input: &str) -> Result<String, MilestoneError> {
    gob_version::parse_semver(input)
        .map(|_| input.to_owned())
        .map_err(|gob_version::VersionError(reason)| {
            tracing::debug!(input, reason, "version refused");
            MilestoneError::BadVersion {
                input: input.to_owned(),
                reason,
            }
        })
}

/// What `milestone new` should do given the milestones that already exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewPlan {
    /// No milestone has the version: create it.
    Create,
    /// An identical milestone exists: nothing to write.
    Already(Box<Milestone>),
}

/// Decide `milestone new`: create, report `already`, or refuse a conflicting repeat.
///
/// # Errors
///
/// [`MilestoneError::Conflict`] when the version exists with a different goal, target or criteria.
pub fn plan_new(
    existing: &[Milestone],
    version: &str,
    goal: &str,
    target: Option<Day>,
    criteria: &[String],
) -> Result<NewPlan, MilestoneError> {
    let Some(m) = existing.iter().find(|m| m.version == version) else {
        return Ok(NewPlan::Create);
    };
    let mut fields = Vec::new();
    if m.goal != goal {
        fields.push("goal");
    }
    if m.target != target {
        fields.push("target");
    }
    if !m
        .criteria
        .iter()
        .map(|c| c.text.as_str())
        .eq(criteria.iter().map(String::as_str))
    {
        fields.push("criteria");
    }
    if fields.is_empty() {
        tracing::debug!(version, "milestone new repeats an identical milestone");
        Ok(NewPlan::Already(Box::new(m.clone())))
    } else {
        Err(MilestoneError::Conflict {
            version: version.to_owned(),
            fields,
        })
    }
}

/// The [`MilestoneError::UnknownVersion`] for `input`, suggesting the closest of `existing`.
// frob:ticket 01M9R5EM9XMGQV2W12H3GFCG9Q
pub fn unknown_version(existing: &[Milestone], input: &str) -> MilestoneError {
    let mut scored: Vec<(usize, &str)> = existing
        .iter()
        .map(|m| {
            (
                gob_text::edit_distance(&m.version, input),
                m.version.as_str(),
            )
        })
        .filter(|(d, _)| *d <= 3)
        .collect();
    scored.sort_unstable();
    MilestoneError::UnknownVersion {
        input: input.to_owned(),
        suggestions: scored
            .into_iter()
            .take(3)
            .map(|(_, v)| v.to_owned())
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_semver() {
        for v in [
            "0.532.0",
            "1.0.0",
            "1.2.3-rc.1",
            "1.2.3+build.5",
            "1.0.0-alpha-1+x",
        ] {
            assert_eq!(validate_semver(v).as_deref(), Ok(v), "{v}");
        }
    }

    #[test]
    fn refuses_non_semver() {
        for v in [
            "", "1", "1.2", "v1.2.3", "01.2.3", "1.2.x", "1.2.3-", "1.2.3-01", "1.2.3+", "1.2.3.4",
        ] {
            assert!(validate_semver(v).is_err(), "{v}");
        }
    }
}
