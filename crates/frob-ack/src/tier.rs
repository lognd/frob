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
use gob_lock::LockEntry;

use crate::error::AckError;
use crate::pins::is_topic_path;

pub use gob_lock::AGENT_PREFIX;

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
    /// `[review]` as committed at the base ref (the default, no runner, when it cannot be read).
    pub review: gob_review::ReviewConfig,
    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    /// `[approval]` as committed at the base ref (`distinct`, floors, models of record) for tier
    /// `dual`; the strict default when it cannot be read.
    pub approval: gob_lock::Policy,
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

/// The text of the working tree's `frob.toml`; empty when there is none.
fn head_text(root: &Path) -> Result<String, AckError> {
    match gob_symbols::read_manifest(&root.join("frob.toml")) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(AckError::Config(format!("cannot read frob.toml: {e}"))),
    }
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
// frob:ticket 01MA5JVHJQ807ZJ4Y8KKPKAMBM
pub fn policy(root: &Path, base_ref: Option<&str>) -> Result<Policy, AckError> {
    let text = head_text(root)?;
    let head = parse_config(&text, "frob.toml")
        .map_err(|e| AckError::Config(format!("frob.toml `[drift.*]`: {e}")))?;
    let doc = ConfigDocument::parse(&text, Path::new("frob.toml"))
        .map_err(|e| AckError::Config(e.to_string()))?;
    let base_name = gob_review::base_name(root, base_ref);
    let resolved =
        gob_review::read_base(root, &base_name, base_ref.is_some()).map_err(AckError::Config)?;
    let mut base_set: Vec<&'static str> = Vec::new();
    let (base_cfg, reviewer_agents, review, used) = if let Some(base) = &resolved {
        let (name, blob) = (base.git_ref.clone(), base.text.clone().unwrap_or_default());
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
        (
            cfg,
            gob_review::reviewers_in(&blob),
            gob_review::review_in(&blob),
            Some(name),
        )
    } else {
        tracing::warn!(base = %base_name, "no base ref resolved; built-in drift tiers and no reviewers apply");
        (
            DriftConfig::default(),
            Vec::new(),
            gob_review::ReviewConfig::default(),
            None,
        )
    };
    let approval = resolved
        .and_then(|b| b.text)
        .map(|t| gob_review::approval_in(&t))
        .unwrap_or_default();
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
        review,
        approval,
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
/// `none` and `self` are met by any row. `review` is judged by the one shared check
/// ([`gob_review::row_meets_review`]): an `agent:NAME` principal that is listed, the subject digest
/// it reviewed and, with `require_verdict`, a stored approving verdict. `dual` needs that twice, from
/// two reviewers distinct under the base ref's `[approval]` (see [`dual_row`]). `human` needs an
/// approver a symbol row cannot record, so no row meets it. `read` reads a repo-relative file.
///
/// # Errors
///
/// What is missing, for a message.
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
pub fn row_meets_tier(
    row: &LockEntry,
    tier: DriftTier,
    reviewer_agents: &[String],
    require_verdict: bool,
    approval: &gob_lock::Policy,
    read: &dyn Fn(&str) -> Option<String>,
) -> Result<(), String> {
    let one = |who: Option<&str>, reviewed: Option<&str>, verdict: Option<&str>| {
        gob_review::row_meets_review(
            who,
            reviewed,
            verdict,
            reviewer_agents,
            require_verdict,
            read,
        )
    };
    match tier {
        DriftTier::None | DriftTier::SelfAck => Ok(()),
        DriftTier::Review => one(
            row.reviewer.as_deref(),
            row.reviewed.as_deref(),
            row.verdict.as_deref(),
        ),
        DriftTier::Dual => dual_row(
            &row_votes(row, reviewer_agents, approval, &one, read),
            approval,
        ),
        DriftTier::Human => {
            Err("tier `human` needs a person's approval, which a lock row cannot record".to_owned())
        }
    }
}

/// The meets-review check of one reviewer mark (principal, reviewed digest, verdict digest).
type MarkCheck<'a> = dyn Fn(Option<&str>, Option<&str>, Option<&str>) -> Result<(), String> + 'a;

/// The votes the two reviewer marks of `row` cast: a mark that meets `review` approves; a listed
/// reviewer's mark whose stored verdict rejects or escalates is a vote against.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
#[must_use]
pub(crate) fn row_votes(
    row: &LockEntry,
    reviewer_agents: &[String],
    approval: &gob_lock::Policy,
    meets: &MarkCheck<'_>,
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<gob_lock::Vote> {
    let second = row.second_review.as_ref();
    let marks = [
        (
            row.reviewer.as_deref(),
            row.reviewed.as_deref(),
            row.verdict.as_deref(),
        ),
        (
            second.map(|s| s.reviewer.as_str()),
            second.map(|s| s.reviewed.as_str()),
            second.map(|s| s.verdict.as_str()),
        ),
    ];
    let mut out = Vec::new();
    for (who, reviewed, verdict) in marks {
        let Some(name) = who.and_then(|w| w.strip_prefix(AGENT_PREFIX)) else {
            continue;
        };
        if meets(who, reviewed, verdict).is_ok() {
            out.push(gob_lock::Vote::reviewer(name, approval, true));
        } else if reviewer_agents.iter().any(|n| n == name)
            && verdict
                .and_then(|v| gob_review::stored_decision(v, read))
                .is_some_and(|d| d != gob_lock::Decision::Approved)
        {
            out.push(gob_lock::Vote::reviewer(name, approval, false));
        }
    }
    out
}

/// Whether the votes of a row meet tier `dual`.
///
/// # Errors
///
/// Why not, with what to do next.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
pub fn dual_row(votes: &[gob_lock::Vote], approval: &gob_lock::Policy) -> Result<(), String> {
    match gob_lock::dual_standing(votes, approval) {
        gob_lock::DualStanding::Satisfied => Ok(()),
        gob_lock::DualStanding::UnderTier(why) => Err(format!(
            "under-tier: {why}; a second listed reviewer with a different model runs `frob ack KEY --review --reviewer NAME --reason \"...\"`"
        )),
        gob_lock::DualStanding::Escalated => Err(
            "escalated: the two reviewers disagree (an approval and a rejection), so a person decides; another reviewer cannot outvote a rejection".to_owned(),
        ),
        gob_lock::DualStanding::Pending => Err(
            "tier `dual` needs two listed reviewers with different models (`frob ack KEY --review`, then again with `--reviewer OTHER`)".to_owned(),
        ),
    }
}

/// A reader of repo-relative files under `root` (the stored verdicts).
pub fn reader(root: &Path) -> impl Fn(&str) -> Option<String> + '_ {
    move |rel| std::fs::read_to_string(root.join(rel)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(who: Option<&str>, digest: Option<&str>, verdict: Option<&str>) -> LockEntry {
        let mut e = LockEntry::new("s", "b", "d", "me", "2026-12-18T00:00:00Z");
        e.reviewer = who.map(str::to_owned);
        e.reviewed = digest.map(str::to_owned);
        e.verdict = verdict.map(str::to_owned);
        e
    }

    // frob:tests crates/frob-ack/src/tier.rs::row_meets_tier
    #[test]
    fn a_self_ack_never_meets_review_and_nothing_meets_dual_or_human() {
        let listed = vec!["rev".to_owned()];
        let doc = r#"{"packet":"p","restated":"r","decision":"approved","answers":[]}"#;
        let v = gob_review::verdict_digest(doc);
        let read = |p: &str| (p == gob_review::verdict_path(&v)).then(|| doc.to_owned());
        let pol = gob_lock::Policy::default();
        let meets = |r: &LockEntry, t, req| row_meets_tier(r, t, &listed, req, &pol, &read);
        assert!(meets(&row(None, None, None), DriftTier::SelfAck, true).is_ok());
        assert!(meets(&row(None, None, None), DriftTier::Review, true).is_err());
        assert!(
            meets(
                &row(Some("me"), Some("d"), Some(&v)),
                DriftTier::Review,
                true
            )
            .is_err()
        );
        let other = row(Some("agent:other"), Some("d"), Some(&v));
        assert!(meets(&other, DriftTier::Review, true).is_err());
        assert!(
            meets(
                &row(Some("agent:rev"), None, Some(&v)),
                DriftTier::Review,
                true
            )
            .is_err()
        );
        let good = row(Some("agent:rev"), Some("d"), Some(&v));
        assert!(meets(&good, DriftTier::Review, true).is_ok());
        // A legacy digest-only row meets `review` only while `require_verdict` is off.
        let legacy = row(Some("agent:rev"), Some("d"), None);
        assert!(meets(&legacy, DriftTier::Review, true).is_err());
        assert!(meets(&legacy, DriftTier::Review, false).is_ok());
        for t in [DriftTier::Dual, DriftTier::Human] {
            assert!(meets(&good, t, true).is_err());
        }
    }

    // frob:tests crates/frob-ack/src/tier.rs::class_of
    #[test]
    fn topic_files_are_tutorial_and_everything_else_doc_code() {
        assert_eq!(class_of("docs/tutorial/frob/first.md"), "tutorial");
        assert_eq!(class_of("src/lib.rs::greet"), "doc-code");
    }
}
