//! The class tier of a lock row and its protection against an in-branch downgrade
//! (docs/design/shared/drift-lock-v2.md 3.4 and slice DL4).
//!
//! A drift class (`doc-code`, `tutorial`) has a tier in `[drift.<class>]` of `frob.toml`. The tier a
//! row must meet is never read from the working tree alone: it is the stricter of the working
//! tree's and the base ref's, so a branch that lowers `tutorial` from `review` to `self` and then
//! self-acks its own edit gains nothing; the downgrade is ignored and reported. The reviewer list
//! is read from the base ref only, so a branch cannot list itself. Every doubt fails closed: an
//! unresolvable base ref falls back to the built-in tiers and an empty reviewer list.

// frob:ticket 01MA5DE7VZ6XPRTG5Q2SYJ016Y

use std::path::Path;

use gob_config::{
    ConfigDocument, DriftClassPolicy, DriftConfig, DriftSeverity, DriftTier, drift_table_key,
};
use gob_git::Repo;
use gob_lock::LockEntry;

use crate::error::AckError;
use crate::pins::is_topic_path;

/// The prefix of a reviewer-agent principal in a lock row.
pub const AGENT_PREFIX: &str = "agent:";

/// The branch a repository's base is taken to be when `[check] base` does not say.
const DEFAULT_BASE: &str = "main";

/// The drift class a lock key belongs to: a tutorial topic file, else a symbol bound to a doc.
#[must_use]
pub fn class_of(key: &str) -> &'static str {
    if is_topic_path(key) {
        "tutorial"
    } else {
        "doc-code"
    }
}

/// A class whose working-tree tier is below the base ref's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Downgrade {
    /// The class.
    pub class: &'static str,
    /// The tier at the base ref (the one that applies).
    pub base: DriftTier,
    /// The tier the working tree asks for (ignored).
    pub head: DriftTier,
}

impl Downgrade {
    /// One line naming what is ignored.
    #[must_use]
    pub fn describe(&self) -> String {
        format!(
            "[drift.{}] tier is `{}` at the base ref and `{}` in the working tree; the lower tier is ignored",
            gob_config::drift_table_key(self.class),
            self.base.as_str(),
            self.head.as_str()
        )
    }
}

/// The tiers and reviewer list that apply to an ack.
#[derive(Debug, Clone)]
pub struct Policy {
    tiers: Vec<(&'static str, DriftTier)>,
    /// `[evidence] reviewer_agents` as committed at the base ref (empty when it cannot be read).
    pub reviewer_agents: Vec<String>,
    /// Tier downgrades the working tree asked for and that were ignored.
    pub downgrades: Vec<Downgrade>,
    /// The ref the base side was read from; `None` when none resolved (built-in tiers apply).
    pub base_ref: Option<String>,
    /// The classes whose `[drift.<class>]` table the working tree or the base ref sets; only these are judged by DRIFT006.
    pub configured: Vec<&'static str>,
    /// Severity and ages per class, the stricter of the working tree and the base ref.
    classes: Vec<DriftClassPolicy>,
}

impl Policy {
    /// The merged severity and age setting of `class` (the built-in one for an unknown class).
    #[must_use]
    pub fn class(&self, class: &str) -> Option<&DriftClassPolicy> {
        self.classes.iter().find(|c| c.class == class)
    }

    /// The tier a row of `class` must meet.
    #[must_use]
    pub fn tier(&self, class: &str) -> DriftTier {
        self.tiers
            .iter()
            .find(|(c, _)| *c == class)
            .map_or(DriftTier::Review, |(_, t)| *t)
    }
}

fn parse_config(text: &str, label: &str) -> Result<DriftConfig, String> {
    ConfigDocument::parse(text, Path::new(label))
        .and_then(|d| DriftConfig::from_document(&d))
        .map_err(|e| e.to_string())
}

fn str_list(doc: &ConfigDocument, key: &str) -> Vec<String> {
    doc.raw(key)
        .and_then(gob_config::toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// The text of the working tree's `frob.toml`; empty when there is none.
fn head_text(root: &Path) -> Result<String, AckError> {
    match gob_symbols::read_manifest(&root.join("frob.toml")) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(AckError::Config(format!("cannot read frob.toml: {e}"))),
    }
}

/// The base-side setting: the blob at the first of `origin/<base>` and `<base>` that resolves.
fn base_side(
    repo: &Repo,
    base: &str,
    explicit: bool,
) -> Result<Option<(String, Option<String>)>, AckError> {
    let candidates = if explicit {
        vec![base.to_owned()]
    } else {
        vec![format!("origin/{base}"), base.to_owned()]
    };
    for cand in candidates {
        if repo.rev_parse(&cand).is_err() {
            continue;
        }
        let blob = repo.read_blob_at(&cand, "frob.toml").ok().flatten();
        return Ok(Some((cand, blob.and_then(|b| String::from_utf8(b).ok()))));
    }
    if explicit {
        return Err(AckError::Config(format!(
            "--base-ref `{base}` does not resolve to a commit"
        )));
    }
    Ok(None)
}

/// The policy that applies to an ack in the repository at `root`.
///
/// `base_ref` overrides the base (`[check] base`, default `main`); an explicit ref that does not
/// resolve is an error, an implicit one falls back to the built-in tiers.
///
/// # Errors
///
/// [`AckError::Config`] when the working tree's `frob.toml` cannot be read or its `[drift.*]`
/// tables are invalid (a broken file can never lower a tier), or an explicit base ref is unknown.
pub fn policy(root: &Path, base_ref: Option<&str>) -> Result<Policy, AckError> {
    let text = head_text(root)?;
    let head = parse_config(&text, "frob.toml")
        .map_err(|e| AckError::Config(format!("frob.toml `[drift.*]`: {e}")))?;
    let doc = ConfigDocument::parse(&text, Path::new("frob.toml"))
        .map_err(|e| AckError::Config(e.to_string()))?;
    let base_name = base_ref
        .map(str::to_owned)
        .or_else(|| doc.raw("check.base")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| DEFAULT_BASE.to_owned());
    let resolved = match Repo::discover(root) {
        Ok(repo) => base_side(&repo, &base_name, base_ref.is_some())?,
        Err(_) if base_ref.is_some() => {
            return Err(AckError::Config(
                "--base-ref needs a git repository".to_owned(),
            ));
        }
        Err(_) => None,
    };
    let mut base_set: Vec<&'static str> = Vec::new();
    let (base_cfg, reviewer_agents, used) = if let Some((name, blob)) = resolved {
        let blob = blob.unwrap_or_default();
        if let Ok(d) = ConfigDocument::parse(&blob, Path::new("frob.toml")) {
            base_set = gob_config::DRIFT_CLASSES
                .into_iter()
                .filter(|c| d.raw(&format!("drift.{}", drift_table_key(c))).is_some())
                .collect();
        }
        let cfg = parse_config(&blob, "frob.toml at the base ref").unwrap_or_else(|e| {
            tracing::warn!(%e, base = %name, "base ref `[drift.*]` invalid; built-in tiers apply");
            DriftConfig::default()
        });
        let reviewers = ConfigDocument::parse(&blob, Path::new("frob.toml"))
            .map(|d| str_list(&d, "evidence.reviewer_agents"))
            .unwrap_or_default();
        (cfg, reviewers, Some(name))
    } else {
        tracing::warn!(base = %base_name, "no base ref resolved; built-in drift tiers and no reviewers apply");
        (DriftConfig::default(), Vec::new(), None)
    };
    let mut tiers = Vec::new();
    let mut downgrades = Vec::new();
    let mut classes = Vec::new();
    let mut configured = Vec::new();
    for h in &head.classes {
        if base_set.contains(&h.class)
            || doc
                .raw(&format!("drift.{}", drift_table_key(h.class)))
                .is_some()
        {
            configured.push(h.class);
        }
        classes.push(strictest(
            h,
            base_cfg
                .class(h.class)
                .filter(|_| base_set.contains(&h.class)),
        ));
        let b = base_cfg
            .class(h.class)
            .map_or(DriftTier::Review, |c| c.tier);
        if h.tier < b {
            downgrades.push(Downgrade {
                class: h.class,
                base: b,
                head: h.tier,
            });
        }
        tiers.push((h.class, h.tier.max(b)));
    }
    Ok(Policy {
        tiers,
        reviewer_agents,
        downgrades,
        base_ref: used,
        configured,
        classes,
    })
}

/// The stricter reading of a class: `error` beats `warn`, the shorter age wins.
fn strictest(head: &DriftClassPolicy, base: Option<&DriftClassPolicy>) -> DriftClassPolicy {
    let Some(base) = base else {
        return head.clone();
    };
    let shorter = |a: Option<u64>, b: Option<u64>| match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    DriftClassPolicy {
        class: head.class,
        tier: head.tier.max(base.tier),
        severity: if head.severity == DriftSeverity::Error || base.severity == DriftSeverity::Error
        {
            DriftSeverity::Error
        } else {
            DriftSeverity::Warn
        },
        warn_after_secs: shorter(head.warn_after_secs, base.warn_after_secs),
        error_after_secs: shorter(head.error_after_secs, base.error_after_secs),
    }
}

/// Whether `row` carries the approval `tier` demands, given the listed reviewer agents.
///
/// `none` and `self` are met by any row. `review` needs an `agent:NAME` principal that is listed
/// and the digest it quoted; a self-ack never meets it. `dual` and `human` need an approver a
/// symbol row cannot record, so no row meets them.
///
/// # Errors
///
/// What is missing, for a message.
pub fn row_meets_tier(
    row: &LockEntry,
    tier: DriftTier,
    reviewer_agents: &[String],
) -> Result<(), String> {
    match tier {
        DriftTier::None | DriftTier::SelfAck => Ok(()),
        DriftTier::Review => {
            let name = row
                .reviewer
                .as_deref()
                .and_then(|r| r.strip_prefix(AGENT_PREFIX))
                .ok_or_else(|| {
                    "the row records no reviewer: a self-ack does not meet tier `review`".to_owned()
                })?;
            if !reviewer_agents.iter().any(|n| n == name) {
                return Err(format!("`{name}` is not a listed reviewer agent"));
            }
            if row.reviewed.as_deref().is_none_or(str::is_empty) {
                return Err("the row records no reviewed digest".to_owned());
            }
            Ok(())
        }
        DriftTier::Dual | DriftTier::Human => Err(format!(
            "tier `{}` needs an approver a lock row cannot record",
            tier.as_str()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(who: Option<&str>, digest: Option<&str>) -> LockEntry {
        let mut e = LockEntry::new("s", "b", "d", "me", "2026-12-18T00:00:00Z");
        e.reviewer = who.map(str::to_owned);
        e.reviewed = digest.map(str::to_owned);
        e
    }

    // frob:tests crates/frob-ack/src/tier.rs::row_meets_tier
    #[test]
    fn a_self_ack_never_meets_review_and_nothing_meets_dual_or_human() {
        let listed = vec!["rev".to_owned()];
        assert!(row_meets_tier(&row(None, None), DriftTier::SelfAck, &listed).is_ok());
        assert!(row_meets_tier(&row(None, None), DriftTier::Review, &listed).is_err());
        assert!(row_meets_tier(&row(Some("me"), Some("d")), DriftTier::Review, &listed).is_err());
        assert!(
            row_meets_tier(
                &row(Some("agent:other"), Some("d")),
                DriftTier::Review,
                &listed
            )
            .is_err()
        );
        assert!(row_meets_tier(&row(Some("agent:rev"), None), DriftTier::Review, &listed).is_err());
        assert!(
            row_meets_tier(
                &row(Some("agent:rev"), Some("d")),
                DriftTier::Review,
                &listed
            )
            .is_ok()
        );
        for t in [DriftTier::Dual, DriftTier::Human] {
            assert!(row_meets_tier(&row(Some("agent:rev"), Some("d")), t, &listed).is_err());
        }
    }

    // frob:tests crates/frob-ack/src/tier.rs::class_of
    #[test]
    fn topic_files_are_tutorial_and_everything_else_doc_code() {
        assert_eq!(class_of("docs/tutorial/frob/first.md"), "tutorial");
        assert_eq!(class_of("src/lib.rs::greet"), "doc-code");
    }
}
