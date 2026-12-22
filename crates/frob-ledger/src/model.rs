//! The ticket data model: enums, the frontmatter struct and the ticket document.
//!
//! Frontmatter is a cache of the event fold (`fold(events) == frontmatter` is
//! the integrity invariant), so every field here is derivable from events.

use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::id::TicketId;

/// Defines a kebab-case string enum with `as_str`, `FromStr`, `Display` and `ALL`.
macro_rules! string_enum {
    ($(#[$meta:meta])* $name:ident { $($(#[$vmeta:meta])* $variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
        pub enum $name {
            $($(#[$vmeta])* #[serde(rename = $text)] $variant),+
        }

        impl $name {
            /// Every variant, in declaration order.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The spelling used in files, flags and JSON.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }

            /// The accepted spellings, for error messages.
            pub const NAMES: &'static [&'static str] = &[$($text),+];
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = ParseEnumError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $($text => Ok(Self::$variant),)+
                    _ => Err(ParseEnumError {
                        what: stringify!($name),
                        input: s.to_owned(),
                        allowed: Self::NAMES,
                    }),
                }
            }
        }
    };
}

/// An unknown spelling of a closed enum.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{input}` is not a valid {what}; expected one of: {}", allowed.join(", "))]
pub struct ParseEnumError {
    /// The enum's type name.
    pub what: &'static str,
    /// The rejected input.
    pub input: String,
    /// The accepted spellings.
    pub allowed: &'static [&'static str],
}

string_enum!(
    /// What kind of work a ticket tracks (a milestone is never a type).
    TicketType {
        /// A large body of work with children.
        Epic => "epic",
        /// A user-visible capability.
        Story => "story",
        /// A unit of engineering work.
        Task => "task",
        /// A defect.
        Bug => "bug",
        /// A security issue.
        Security => "security",
        /// Documentation work.
        Docs => "docs",
        /// A property that must keep holding.
        Invariant => "invariant",
        /// An operational incident.
        Incident => "incident",
        /// Maintenance with no user-visible effect.
        Chore => "chore",
        /// A repo-declared type.
        Custom => "custom",
    }
);

string_enum!(
    /// The fixed workflow categories; `blocked` is derived, never stored.
    Category {
        /// Awaiting a decision to accept the ticket.
        Triage => "triage",
        /// Accepted and queued.
        Todo => "todo",
        /// Being worked.
        InProgress => "in-progress",
        /// Terminal; carries an outcome.
        Done => "done",
    }
);

string_enum!(
    /// Why a ticket reached `done`.
    Outcome {
        /// The work was completed and verified.
        Fixed => "fixed",
        /// Deliberately not done.
        WontFix => "wont-fix",
        /// Another ticket covers it.
        Duplicate => "duplicate",
        /// The report is not valid.
        Invalid => "invalid",
        /// Completed work with nothing to "fix" (a feature, a chore).
        Done => "done",
    }
);

string_enum!(
    /// Urgency, ascending.
    Priority {
        /// Whenever.
        Low => "low",
        /// The default.
        Medium => "medium",
        /// Soon.
        High => "high",
        /// Now.
        Critical => "critical",
    }
);

string_enum!(
    /// Class of service: how a ticket is treated by the WIP limit and by ordering.
    Class {
        /// A critical fix: may exceed the repository WIP limit, at most `expedite_max` at a time.
        Expedite => "expedite",
        /// Ranked by its due date.
        FixedDate => "fixed-date",
        /// The default.
        Standard => "standard",
        /// Chores and debt, capped as a share of each cycle's points.
        Intangible => "intangible",
    }
);

impl Class {
    /// True for the default class, which is never written to a file.
    pub const fn is_standard(&self) -> bool {
        matches!(self, Self::Standard)
    }
}

#[allow(
    clippy::derivable_impls,
    reason = "string_enum! cannot mark a #[default] variant"
)]
impl Default for Class {
    fn default() -> Self {
        Self::Standard
    }
}

string_enum!(
    /// Subtype of a `comment` event.
    CommentSubtype {
        /// A plain note.
        Note => "note",
        /// A decision and its reasons.
        Decision => "decision",
        /// An open question.
        Question => "question",
        /// An answer to a question.
        Answer => "answer",
    }
);

string_enum!(
    /// Kinds of exception recorded in M1 (hotfix arrives later).
    ExceptionKind {
        /// A finding is accepted with a reason.
        Accept => "accept",
        /// A finding is deferred to a later ticket.
        Defer => "defer",
    }
);

string_enum!(
    /// What a `triage` event decided about a ticket in the inbox.
    TriageAction {
        /// Moved from triage to todo.
        Accept => "accept",
        /// Closed wont-fix.
        Decline => "decline",
        /// Hidden from the inbox until a date.
        Snooze => "snooze",
        /// Closed as a duplicate of another ticket.
        Duplicate => "duplicate",
    }
);

string_enum!(
    /// Whether a `link` event adds or removes an edge.
    LinkOp {
        /// Add the edge.
        Add => "add",
        /// Remove the edge.
        Remove => "remove",
    }
);

impl Category {
    /// True for `done`, the only terminal category.
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Done)
    }
}

/// Story points: a positive whole number; the project's [`PointScale`] decides which values may be entered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Points(u8);

impl Points {
    /// The values the default (Fibonacci) scale accepts.
    pub const ALLOWED: [u8; 6] = [1, 2, 3, 5, 8, 13];

    /// Validate `n` as story points: any positive number (the scale is checked at write time).
    ///
    /// # Errors
    ///
    /// [`PointsError`] when `n` is zero.
    pub fn new(n: u8) -> Result<Self, PointsError> {
        if n == 0 {
            Err(PointsError("0".to_owned()))
        } else {
            Ok(Self(n))
        }
    }

    /// The numeric value.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// A rejected points value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("points must be a whole number from 1 to 255 (got {0})")]
pub struct PointsError(pub String);

string_enum!(
    /// Which point values a ticket may be entered with (`[pm] point_scale`).
    PointScale {
        /// Fibonacci steps: 1, 2, 3, 5, 8 or 13.
        Fibonacci => "fibonacci",
        /// Any whole number from 1 up.
        Integer => "integer",
    }
);

/// A points value the configured scale refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("points must be {} on the {scale} scale (got {got})", .scale.describe())]
pub struct ScaleError {
    /// The scale that refused it.
    pub scale: PointScale,
    /// The refused value.
    pub got: u8,
}

impl PointScale {
    /// Human wording of the accepted values.
    fn describe(self) -> &'static str {
        match self {
            Self::Fibonacci => "one of 1, 2, 3, 5, 8, 13",
            Self::Integer => "a whole number from 1 to 255",
        }
    }

    /// True when `n` may be entered on this scale.
    pub fn allows(self, n: u8) -> bool {
        match self {
            Self::Fibonacci => Points::ALLOWED.contains(&n),
            Self::Integer => n > 0,
        }
    }

    /// Validate `n` against this scale.
    ///
    /// # Errors
    ///
    /// [`ScaleError`] when the scale does not allow `n`.
    pub fn check(self, n: Points) -> Result<Points, ScaleError> {
        if self.allows(n.get()) {
            Ok(n)
        } else {
            tracing::debug!(scale = %self, points = n.get(), "points refused by scale");
            Err(ScaleError {
                scale: self,
                got: n.get(),
            })
        }
    }
}

// frob:ticket 01M9PXVKFZGQZMXAXPRNQE5MJS
impl FromStr for Points {
    type Err = PointsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let n: i64 = s
            .trim()
            .parse()
            .map_err(|_| PointsError(s.trim().to_owned()))?;
        u8::try_from(n)
            .map_err(|_| PointsError(n.to_string()))
            .and_then(Self::new)
    }
}

impl Serialize for Points {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(self.0)
    }
}

impl<'de> Deserialize<'de> for Points {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let n = i64::deserialize(d)?;
        u8::try_from(n)
            .map_err(|_| PointsError(n.to_string()))
            .and_then(Self::new)
            .map_err(serde::de::Error::custom)
    }
}

impl JsonSchema for Points {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Points".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "integer", "minimum": 1, "maximum": 255 })
    }
}

pub use gob_time::Stamp;

string_enum!(
    /// Link kinds of the canonical table (tickets.md section 3), both directions.
    LinkKind {
        /// This ticket blocks the target.
        Blocks => "blocks",
        /// The target blocks this ticket.
        BlockedBy => "blocked-by",
        /// Related, symmetric.
        Relates => "relates",
        /// This ticket duplicates the target.
        Duplicates => "duplicates",
        /// The target duplicates this ticket.
        DuplicatedBy => "duplicated-by",
        /// This ticket causes the target.
        Causes => "causes",
        /// The target causes this ticket.
        CausedBy => "caused-by",
        /// This ticket was split out of the target.
        SplitFrom => "split-from",
        /// The target was split out of this ticket.
        Splits => "splits",
        /// This ticket was discovered while working the target.
        DiscoveredFrom => "discovered-from",
        /// The target was discovered while working this ticket.
        Spawned => "spawned",
        /// This ticket enables the target story.
        EnablerFor => "enabler-for",
        /// The target enables this story.
        EnabledBy => "enabled-by",
        /// This ticket supersedes the target.
        Supersedes => "supersedes",
        /// The target supersedes this ticket.
        SupersededBy => "superseded-by",
    }
);

/// One typed edge stored on its source ticket.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Link {
    /// Link kind, in the direction written from this ticket.
    pub kind: LinkKind,
    /// The other ticket.
    pub target: TicketId,
}

/// One acceptance criterion and whether evidence is bound to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Acceptance {
    /// The criterion text.
    pub text: String,
    /// True once evidence is bound (arrives with frob-evidence; false in M1).
    #[serde(default)]
    pub bound: bool,
}

/// The TOML frontmatter of `ticket.md`: the fold of the ticket's events.
///
/// Table-valued fields come last so the TOML writer emits plain values first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Frontmatter {
    /// The ticket id (also the directory name).
    pub id: TicketId,
    /// Ticket title.
    pub title: String,
    /// Ticket type.
    #[serde(rename = "type")]
    pub ty: TicketType,
    /// Free-form flavour, for example `user_story`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flavour: Option<String>,
    /// Workflow category (`blocked` is derived and never stored).
    pub category: Category,
    /// Terminal outcome; present exactly when the category is `done`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<Outcome>,
    /// Priority.
    pub priority: Priority,
    /// Class of service; absent in a file means `standard`.
    #[serde(default, skip_serializing_if = "Class::is_standard")]
    pub class: Class,
    /// Due date, ordering fixed-date tickets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due: Option<Stamp>,
    /// Story points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub points: Option<Points>,
    /// Idle window for this ticket's claim, in days; 0 means never evict.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_idle_days: Option<u32>,
    /// Parent ticket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<TicketId>,
    /// Who filed the ticket.
    pub reporter: String,
    /// Optional assignee.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    /// Creation time.
    pub created: Stamp,
    /// Time of the latest event.
    pub updated: Stamp,
    /// Story persona.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persona: Option<String>,
    /// Story capability.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<String>,
    /// Story outcome text ("so that ...").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome_text: Option<String>,
    /// Key that made `ticket new` idempotent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// Ids from other systems (v1 ids such as `T-0042`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// Design anchors this ticket implements (`design:<anchor>` links into the grimble graph show).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implements: Vec<String>,
    /// Labels.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    /// Write-scope globs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scope: Vec<String>,
    /// Typed edges to other tickets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<Link>,
    /// Acceptance criteria.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<Acceptance>,
}

/// A whole ticket document: frontmatter plus markdown body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Ticket {
    /// The frontmatter.
    pub front: Frontmatter,
    /// The markdown body, normalized (no leading blank line, no trailing newlines).
    pub body: String,
}

/// Strip leading blank lines and trailing newlines so bodies compare stably.
pub fn normalize_body(body: &str) -> String {
    body.trim_start_matches(['\n', '\r'])
        .trim_end_matches(['\n', '\r'])
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_accept_positive_numbers_and_scales_gate_values() {
        assert!("5".parse::<Points>().is_ok());
        assert!("4".parse::<Points>().is_ok());
        assert!("0".parse::<Points>().is_err());
        assert!("x".parse::<Points>().is_err());
        let four = Points::new(4).unwrap();
        assert!(PointScale::Fibonacci.check(four).is_err());
        assert!(PointScale::Integer.check(four).is_ok());
        assert!(
            PointScale::Fibonacci
                .check(four)
                .unwrap_err()
                .to_string()
                .contains("1, 2, 3, 5, 8, 13")
        );
    }

    #[test]
    fn a_refused_points_value_is_quoted_as_typed() {
        // frob:ticket 01M9PXVKFZGQZMXAXPRNQE5MJS
        // frob:tests crates/frob-ledger/src/model.rs::Points.from_str
        for typed in ["1.5", "abc", "0", "-1", "1000000"] {
            let msg = typed.parse::<Points>().unwrap_err().to_string();
            assert!(msg.ends_with(&format!("(got {typed})")), "{msg}");
        }
        assert!("5".parse::<Points>().is_ok());
    }

    #[test]
    fn enums_round_trip_through_text() {
        for c in Category::ALL {
            assert_eq!(c.as_str().parse::<Category>().ok(), Some(*c));
        }
        let err = "blocked".parse::<Category>().unwrap_err();
        assert!(err.to_string().contains("in-progress"));
    }

    #[test]
    fn stamp_renders_utc_seconds() {
        let s: Stamp = "2026-10-02T14:03:11Z".parse().expect("parse");
        assert_eq!(s.to_string(), "2026-10-02T14:03:11Z");
        let off: Stamp = "2026-10-02T16:03:11+02:00".parse().expect("parse");
        assert_eq!(off, s);
    }
}
