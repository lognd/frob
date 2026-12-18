//! The `[drift.<class>]` tables of `frob.toml`: the required approval tier, severity and age ladder of each drift-lock class
//! (docs/design/shared/drift-lock-v2.md 3.4 and 3.5, slice DL1).
//!
//! The classes are a closed set. A class name or tier spelling the build does not know is a config error, never a default,
//! and no value here can lower a class below its floor: a derived class (`generated-pin`) has no approval at all, every
//! authored class needs at least `self`. Nothing here writes or reads `frob.lock`; the tier only says what a later reader of a
//! link row must demand, so a hand-edited lock still cannot satisfy it.

// frob:ticket 01MA5ASDW5WPBAA7DB6J851AJM

use crate::{ConfigDocument, ConfigError, ConfigTable};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The drift classes as lock rows and `frob stale --class` spell them, in the order the design lists them.
pub const DRIFT_CLASSES: [&str; 4] = ["doc-code", "doc-doc", "tutorial", "generated-pin"];

/// The `[drift.<key>]` table key of `class`: config table names are `snake_case` (`doc-code` is `doc_code`).
#[must_use]
pub fn drift_table_key(class: &str) -> String {
    class.replace('-', "_")
}

/// Who must approve a stale link of a class (`none < self < review < dual < human`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum DriftTier {
    /// Derived: regeneration equality (GEN001) is the gate and nothing is approved.
    None,
    /// Any principal that is not forbidden, with a reason.
    #[serde(rename = "self")]
    SelfAck,
    /// An independent human or listed reviewer agent that is not an author of the change.
    Review,
    /// One independent human, or two distinct independent reviewer principals.
    Dual,
    /// One independent human.
    Human,
}

impl DriftTier {
    /// The spelling used in `frob.toml`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::SelfAck => "self",
            Self::Review => "review",
            Self::Dual => "dual",
            Self::Human => "human",
        }
    }
}

/// How a stale link of a class is reported before any age ladder applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum DriftSeverity {
    /// A stale link fails `frob check`.
    Error,
    /// A stale link is reported but does not fail the check.
    Warn,
}

macro_rules! drift_class_table {
    ($(#[$meta:meta])* $name:ident, $table:literal, $tier:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone, ConfigTable)]
        #[config(table = $table)]
        pub struct $name {
            /// Approval a stale link of this class needs: `self`, `review`, `dual` or `human`; `generated-pin` is always `none`.
            #[config(default = $tier)]
            pub tier: DriftTier,
            /// How a stale link is reported: `error` (default) or `warn`.
            #[config(default = DriftSeverity::Error)]
            pub severity: DriftSeverity,
            /// Age (`3d`, `12h`, `2w`) after which a stale link is reported as a warning; empty means no warning step. Age never makes a stale link pass.
            #[config(default = String::new())]
            pub warn_after: String,
            /// Age (`14d`) after which a stale link is an error; empty means an error from day one.
            #[config(default = String::new())]
            pub error_after: String,
        }
    };
}

drift_class_table!(
    /// `[drift.doc_code]`: a doc section bound to a symbol (the `frob:doc` links).
    DriftDocCodeTable, "drift.doc_code", DriftTier::SelfAck
);
drift_class_table!(
    /// `[drift.doc_doc]`: one doc section bound to another.
    DriftDocDocTable, "drift.doc_doc", DriftTier::SelfAck
);
drift_class_table!(
    /// `[drift.tutorial]`: a tutorial topic or set (owner decision O1: reviewed by default).
    DriftTutorialTable, "drift.tutorial", DriftTier::Review
);
drift_class_table!(
    /// `[drift.generated_pin]`: a derived file; GEN001 is the only gate, so the tier is `none`.
    DriftGeneratedPinTable, "drift.generated_pin", DriftTier::None
);

/// The validated setting of one drift class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftClassPolicy {
    /// The class name (one of [`DRIFT_CLASSES`]).
    pub class: &'static str,
    /// The approval tier a stale link needs.
    pub tier: DriftTier,
    /// The base severity.
    pub severity: DriftSeverity,
    /// Seconds after which a stale link warns, if set.
    pub warn_after_secs: Option<u64>,
    /// Seconds after which a stale link errors, if set.
    pub error_after_secs: Option<u64>,
}

/// Every drift class's validated setting, in [`DRIFT_CLASSES`] order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriftConfig {
    /// One policy per class.
    pub classes: Vec<DriftClassPolicy>,
}

impl Default for DriftConfig {
    fn default() -> Self {
        Self::from_document(
            &ConfigDocument::parse("", std::path::Path::new("frob.toml"))
                .expect("empty config parses"),
        )
        .expect("defaults validate")
    }
}

/// Parse `3d`, `12h` or `2w` into seconds; `None` for anything else, including zero.
#[must_use]
pub fn parse_age(text: &str) -> Option<u64> {
    let unit = text.chars().last()?;
    let per = match unit {
        'h' => 3600,
        'd' => 86_400,
        'w' => 604_800,
        _ => return None,
    };
    let n: u64 = text[..text.len() - 1].parse().ok().filter(|n| *n > 0)?;
    n.checked_mul(per)
}

impl DriftConfig {
    /// The policy of `class`, or `None` for a class that does not exist.
    #[must_use]
    pub fn class(&self, class: &str) -> Option<&DriftClassPolicy> {
        self.classes.iter().find(|c| c.class == class)
    }

    /// Load and validate every `[drift.<class>]` table of `doc`.
    ///
    /// # Errors
    ///
    /// [`ConfigError`] for an unknown class (with the nearest known one), an unknown key or tier, a malformed or zero age,
    /// `warn_after` not before `error_after`, a tier of `none` on an authored class, a tier other than `none` on
    /// `generated-pin`, or an age or `warn` severity on `generated-pin`.
    pub fn from_document(doc: &ConfigDocument) -> Result<Self, ConfigError> {
        if let Some(root) = doc.raw("drift") {
            let table = root
                .as_table()
                .ok_or_else(|| invalid("drift", "expected a table".to_owned()))?;
            for key in table.keys() {
                if !DRIFT_CLASSES.iter().any(|c| drift_table_key(c) == *key) {
                    let keys: Vec<String> =
                        DRIFT_CLASSES.iter().map(|c| drift_table_key(c)).collect();
                    let near = keys
                        .iter()
                        .max_by(|a, b| {
                            strsim::jaro_winkler(a, key).total_cmp(&strsim::jaro_winkler(b, key))
                        })
                        .cloned()
                        .unwrap_or_default();
                    return Err(invalid(
                        "drift",
                        format!(
                            "unknown drift class `{key}`; the tables are {} (did you mean `{near}`?)",
                            keys.join(", ")
                        ),
                    ));
                }
            }
        }
        let rows = [
            ("doc-code", fields(doc.table::<DriftDocCodeTable>()?.value)),
            ("doc-doc", fields(doc.table::<DriftDocDocTable>()?.value)),
            ("tutorial", fields(doc.table::<DriftTutorialTable>()?.value)),
            (
                "generated-pin",
                fields(doc.table::<DriftGeneratedPinTable>()?.value),
            ),
        ];
        let mut classes = Vec::new();
        for (class, (tier, severity, warn, error)) in rows {
            classes.push(validate(class, tier, severity, &warn, &error)?);
        }
        Ok(Self { classes })
    }
}

type Fields = (DriftTier, DriftSeverity, String, String);

fn fields<T: Into<Fields>>(t: T) -> Fields {
    t.into()
}

macro_rules! into_fields {
    ($($t:ty),*) => {$(
        impl From<$t> for Fields {
            fn from(t: $t) -> Self {
                (t.tier, t.severity, t.warn_after, t.error_after)
            }
        }
    )*};
}
into_fields!(
    DriftDocCodeTable,
    DriftDocDocTable,
    DriftTutorialTable,
    DriftGeneratedPinTable
);

fn invalid(table: &str, message: String) -> ConfigError {
    ConfigError::Invalid {
        table: table.to_owned(),
        message,
    }
}

fn validate(
    class: &'static str,
    tier: DriftTier,
    severity: DriftSeverity,
    warn: &str,
    error: &str,
) -> Result<DriftClassPolicy, ConfigError> {
    let table = format!("drift.{}", drift_table_key(class));
    let age = |key: &str, text: &str| -> Result<Option<u64>, ConfigError> {
        if text.is_empty() {
            return Ok(None);
        }
        parse_age(text).map(Some).ok_or_else(|| {
            invalid(
                &table,
                format!(
                    "{key} = \"{text}\" is not an age; write a positive count and h, d or w (`3d`)"
                ),
            )
        })
    };
    let warn_after_secs = age("warn_after", warn)?;
    let error_after_secs = age("error_after", error)?;
    if class == "generated-pin" {
        if tier != DriftTier::None {
            return Err(invalid(
                &table,
                format!(
                    "tier = \"{}\" is not allowed: a derived class has no approval, its tier is `none`",
                    tier.as_str()
                ),
            ));
        }
        if severity != DriftSeverity::Error
            || warn_after_secs.is_some()
            || error_after_secs.is_some()
        {
            return Err(invalid(
                &table,
                "severity and ages are not settable: GEN001 is the only gate of a derived class"
                    .to_owned(),
            ));
        }
    } else if tier == DriftTier::None {
        return Err(invalid(&table, "tier = \"none\" would let a stale authored link pass unapproved; the lowest tier is `self`".to_owned()));
    }
    if let (Some(w), Some(e)) = (warn_after_secs, error_after_secs)
        && w >= e
    {
        return Err(invalid(
            &table,
            format!("warn_after = \"{warn}\" must be shorter than error_after = \"{error}\""),
        ));
    }
    Ok(DriftClassPolicy {
        class,
        tier,
        severity,
        warn_after_secs,
        error_after_secs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(text: &str) -> Result<DriftConfig, ConfigError> {
        DriftConfig::from_document(&ConfigDocument::parse(
            text,
            std::path::Path::new("frob.toml"),
        )?)
    }

    // frob:tests crates/gob-config/src/drift.rs::DriftConfig
    #[test]
    fn defaults_follow_the_design_and_never_drop_below_self() {
        let c = DriftConfig::default();
        let t = |n: &str| c.class(n).unwrap().tier;
        assert_eq!(t("doc-code"), DriftTier::SelfAck);
        assert_eq!(t("doc-doc"), DriftTier::SelfAck);
        assert_eq!(t("tutorial"), DriftTier::Review);
        assert_eq!(t("generated-pin"), DriftTier::None);
        assert!(
            c.classes
                .iter()
                .all(|p| p.severity == DriftSeverity::Error && p.warn_after_secs.is_none())
        );
    }

    // frob:tests crates/gob-config/src/drift.rs::DriftConfig
    #[test]
    fn a_class_can_be_raised_and_aged() {
        let c =
            load("[drift.doc_code]\ntier = \"dual\"\nwarn_after = \"3d\"\nerror_after = \"2w\"\n")
                .unwrap();
        let p = c.class("doc-code").unwrap();
        assert_eq!(p.tier, DriftTier::Dual);
        assert_eq!(
            (p.warn_after_secs, p.error_after_secs),
            (Some(259_200), Some(1_209_600))
        );
    }

    // frob:tests crates/gob-config/src/drift.rs::DriftConfig
    #[test]
    fn unknown_class_tier_key_and_age_fail_closed() {
        let msg = |t: &str| load(t).unwrap_err().to_string();
        assert!(msg("[drift.doc_cod]\ntier = \"self\"\n").contains("did you mean `doc_code`"));
        assert!(!msg("[drift.tutorial]\ntier = \"reviewer\"\n").is_empty());
        assert!(!msg("[drift.tutorial]\nbogus = 1\n").is_empty());
        assert!(msg("[drift.doc_code]\nwarn_after = \"soon\"\n").contains("not an age"));
        assert!(msg("[drift.doc_code]\nwarn_after = \"0d\"\n").contains("not an age"));
        assert!(
            msg("[drift.doc_code]\nwarn_after = \"9d\"\nerror_after = \"3d\"\n")
                .contains("shorter")
        );
    }

    // frob:tests crates/gob-config/src/drift.rs::DriftConfig
    #[test]
    fn no_value_lowers_a_class_below_its_floor() {
        for class in ["doc-code", "doc-doc", "tutorial"] {
            let e = load(&format!(
                "[drift.{}]\ntier = \"none\"\n",
                drift_table_key(class)
            ))
            .unwrap_err()
            .to_string();
            assert!(e.contains("lowest tier is `self`"), "{class}: {e}");
        }
        assert!(load("[drift.generated_pin]\ntier = \"review\"\n").is_err());
        assert!(load("[drift.generated_pin]\nseverity = \"warn\"\n").is_err());
        assert!(load("[drift.generated_pin]\nwarn_after = \"1d\"\n").is_err());
        assert!(load("[drift.generated_pin]\ntier = \"none\"\n").is_ok());
    }

    // frob:tests crates/gob-config/src/drift.rs::DriftConfig
    #[test]
    fn the_drift_table_is_a_known_frob_table() {
        assert!(crate::tables::reads("frob", "drift"));
        assert!(
            crate::tables::unknown_tables(&toml::Value::Table(
                "[drift.tutorial]\n".parse().unwrap()
            ))
            .is_empty()
        );
    }
}
