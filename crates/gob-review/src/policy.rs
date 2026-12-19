//! `frob.toml` at the base ref: the one place the reviewer list is read from.

// frob:ticket 01MA5JVHJQ807ZJ4Y8KKPKAMBM

use std::path::Path;

use gob_git::Repo;

/// The branch a repository's base is taken to be when `[check] base` does not say.
const DEFAULT_BASE: &str = "main";

/// `frob.toml` as committed at a base ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BaseFile {
    /// The ref it was read from (`origin/main`, `main`, or the explicit one).
    pub git_ref: String,
    /// The file's text; `None` when the base ref has no `frob.toml` (or it is not UTF-8).
    pub text: Option<String>,
}

/// The reviewer list that applies, and where it came from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Reviewers {
    /// `[evidence] reviewer_agents` at the base ref; empty when it cannot be read.
    pub names: Vec<String>,
    /// The ref it was read from; `None` when none resolved.
    pub base_ref: Option<String>,
}

fn string_list(text: &str, table: &str, key: &str) -> Option<Vec<String>> {
    text.parse::<toml::Table>()
        .ok()?
        .get(table)?
        .get(key)?
        .as_array()?
        .iter()
        .map(|v| v.as_str().map(str::to_owned))
        .collect()
}

/// `[evidence] reviewer_agents` of a `frob.toml` text. Empty when absent or when any element is not a string.
#[must_use]
pub fn reviewers_in(text: &str) -> Vec<String> {
    string_list(text, "evidence", "reviewer_agents").unwrap_or_default()
}

/// `[check] base` of a `frob.toml` text.
#[must_use]
pub fn check_base_in(text: &str) -> Option<String> {
    text.parse::<toml::Table>()
        .ok()?
        .get("check")?
        .get("base")?
        .as_str()
        .map(str::to_owned)
}

/// The base branch: `explicit`, else `[check] base` of the `frob.toml` committed on the default
/// branch (`origin/main`, then `main`), else `main`. Never the working tree's own file, so a
/// branch cannot name itself as its base.
// frob:ticket 01MA5PA7T19XJ3SNFMJD5E4PBF
#[must_use]
pub fn base_name(root: &Path, explicit: Option<&str>) -> String {
    if let Some(e) = explicit {
        return e.to_owned();
    }
    if let Ok(repo) = Repo::discover(root) {
        for cand in [format!("origin/{DEFAULT_BASE}"), DEFAULT_BASE.to_owned()] {
            if repo.rev_parse(&cand).is_err() {
                continue;
            }
            let named = repo
                .read_blob_at(&cand, "frob.toml")
                .ok()
                .flatten()
                .and_then(|b| String::from_utf8(b).ok())
                .and_then(|t| check_base_in(&t));
            return named.unwrap_or_else(|| DEFAULT_BASE.to_owned());
        }
    }
    DEFAULT_BASE.to_owned()
}

/// `frob.toml` at the first of `origin/<base>` and `<base>` that resolves (only `<base>` when `explicit`).
///
/// `Ok(None)` when nothing resolves and the base was not explicit: the caller falls back to its
/// built-in, strictest setting.
///
/// # Errors
///
/// A message when an explicit base does not resolve or there is no repository to resolve it in.
pub fn read_base(root: &Path, base: &str, explicit: bool) -> Result<Option<BaseFile>, String> {
    let repo = match Repo::discover(root) {
        Ok(repo) => repo,
        Err(_) if explicit => return Err("--base-ref needs a git repository".to_owned()),
        Err(_) => return Ok(None),
    };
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
        return Ok(Some(BaseFile {
            git_ref: cand,
            text: blob.and_then(|b| String::from_utf8(b).ok()),
        }));
    }
    if explicit {
        return Err(format!("--base-ref `{base}` does not resolve to a commit"));
    }
    Ok(None)
}

/// The reviewer list of the repository at `root`, read at the base ref named by the base side's
/// `[check] base` committed on the default branch (see [`base_name`]). Nobody is listed when no base resolves.
#[must_use]
pub fn reviewers_at_base(root: &Path) -> Reviewers {
    if let Ok(Some(base)) = read_base(root, &base_name(root, None), false) {
        return Reviewers {
            names: base.text.as_deref().map(reviewers_in).unwrap_or_default(),
            base_ref: Some(base.git_ref),
        };
    }
    tracing::warn!("no base ref resolved; no reviewer agent is listed");
    Reviewers::default()
}

/// `[review]` of the base ref's `frob.toml`: who reviews and how the runner is launched.
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewConfig {
    /// The reviewer name the runner's verdicts are recorded under (`agent:NAME`).
    pub reviewer: Option<String>,
    /// The argv launched (no shell); empty when no runner is configured.
    pub runner: Vec<String>,
    /// Wall-clock limit for one review.
    pub timeout_secs: u64,
    /// Output cap for one review.
    pub max_output_bytes: usize,
    /// Whether a row with a reviewer and no stored verdict fails the `review` tier (default true; a legacy digest-only row then stops meeting `review`).
    pub require_verdict: bool,
}

impl Default for ReviewConfig {
    fn default() -> Self {
        Self {
            reviewer: None,
            runner: Vec::new(),
            timeout_secs: 300,
            max_output_bytes: 262_144,
            require_verdict: true,
        }
    }
}

/// `[review]` of a `frob.toml` text; anything malformed leaves the default (no runner).
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
#[must_use]
pub fn review_in(text: &str) -> ReviewConfig {
    let mut c = ReviewConfig::default();
    let Some(t) = text
        .parse::<toml::Table>()
        .ok()
        .and_then(|t| t.get("review").and_then(toml::Value::as_table).cloned())
    else {
        return c;
    };
    c.reviewer = t
        .get("reviewer")
        .and_then(|v| v.as_str())
        .map(str::to_owned);
    c.runner = string_list(text, "review", "runner").unwrap_or_default();
    if let Some(n) = t.get("timeout_secs").and_then(toml::Value::as_integer) {
        c.timeout_secs = u64::try_from(n).unwrap_or(c.timeout_secs);
    }
    if let Some(n) = t.get("max_output_bytes").and_then(toml::Value::as_integer) {
        c.max_output_bytes = usize::try_from(n).unwrap_or(c.max_output_bytes);
    }
    c.require_verdict = t
        .get("require_verdict")
        .and_then(toml::Value::as_bool)
        .unwrap_or(true);
    c
}

/// `[review]` at the base ref of the repository at `root` (the default, no runner, when no base resolves).
// frob:ticket 01MA5KJZNKWY8V79RNCWAAFRKG
#[must_use]
pub fn review_at_base(root: &Path) -> ReviewConfig {
    match read_base(root, &base_name(root, None), false) {
        Ok(Some(base)) => base.text.as_deref().map(review_in).unwrap_or_default(),
        _ => ReviewConfig::default(),
    }
}

/// `[approval]` of a `frob.toml` text as a [`gob_lock::Policy`] (tiers, `distinct`, assurance
/// floors and principals with their models of record). Absent: the default policy. Malformed: the
/// default too, which is the strict one (`dual` needs `key`), so a broken table can never lower a floor.
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
#[must_use]
pub fn approval_in(text: &str) -> gob_lock::Policy {
    let Some(table) = text
        .parse::<toml::Table>()
        .ok()
        .and_then(|t| t.get("approval").and_then(toml::Value::as_table).cloned())
    else {
        return gob_lock::Policy::default();
    };
    gob_lock::Policy::from_table(&table).unwrap_or_else(|e| {
        tracing::warn!(%e, "base ref [approval] is malformed; the default policy applies");
        gob_lock::Policy::default()
    })
}

/// `[approval]` at the base ref of the repository at `root` (the default policy when no base resolves).
// frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
#[must_use]
pub fn approval_at_base(root: &Path) -> gob_lock::Policy {
    match read_base(root, &base_name(root, None), false) {
        Ok(Some(base)) => base.text.as_deref().map(approval_in).unwrap_or_default(),
        _ => gob_lock::Policy::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA5Z1HEFZZ63X51BFXXX2T72
    // frob:tests crates/gob-review/src/policy.rs::approval_in
    #[test]
    fn the_approval_table_gives_models_of_record_and_floors() {
        let text = "[approval]\ndistinct = \"model\"\nassurance = { dual = \"process\" }\n[[approval.principal]]\nid = \"rev-a\"\nclass = \"reviewer\"\nmodel = \"m1\"\n";
        let p = approval_in(text);
        assert_eq!(gob_lock::model_of(&p, "rev-a").as_deref(), Some("m1"));
        assert_eq!(
            p.floor_for(gob_lock::PrincipalClass::Reviewer, gob_lock::Tier::Dual),
            gob_lock::Assurance::Process
        );
    }

    // frob:ticket 01MA3WD0MYGQ7GS70DPXHY6MP9
    // frob:tests crates/gob-review/src/policy.rs::approval_in
    #[test]
    fn a_broken_approval_table_stays_strict_and_an_empty_one_is_the_default() {
        let broken = approval_in("[approval]\nassurance = { dual = \"loose\" }\n");
        assert_eq!(
            broken.floor_for(gob_lock::PrincipalClass::Reviewer, gob_lock::Tier::Dual),
            gob_lock::Assurance::Key
        );
        assert_eq!(approval_in(""), gob_lock::Policy::default());
    }
}
