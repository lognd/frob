//! Changed-only mode: `--base REF` and `--ticket-scope PATH,...` narrow the findings a run reports.
//!
//! The rules still see the whole project (a token edit can break a stylesheet nobody touched), so
//! narrowing is a view over the findings: a finding in a file outside the scope is hidden and
//! counted in a warning. A finding with no file (a project-level finding) always stays, and a
//! narrowed report carries `scope` so `baseline prune` never mistakes it for a full run.

// frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7

use std::collections::BTreeSet;
use std::path::Path;

use gob_check::{CheckError, CheckReport};

/// The files a narrowed run keeps findings for.
#[derive(Debug, Default)]
pub(crate) struct Scope {
    /// Files changed since the merge-base with `--base`, relative to the crunk root.
    changed: Option<BTreeSet<String>>,
    /// `--ticket-scope` entries: a file, or a directory every file under which is in scope.
    paths: Option<Vec<String>>,
    /// Human label stored in [`CheckReport::scope`].
    label: Option<String>,
}

impl Scope {
    /// Resolve the options; a `--base` that cannot be diffed is an error, never a silent full run.
    // frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
    pub(crate) fn resolve(
        root: &Path,
        base: Option<&str>,
        ticket_scope: Option<&[String]>,
    ) -> Result<Self, CheckError> {
        if base.is_none() && ticket_scope.is_none() {
            return Err(CheckError::Base(
                "--changed needs a scope: give --base REF (files changed since its merge-base) and/or --ticket-scope PATH"
                    .to_owned(),
            ));
        }
        let changed = base.map(|b| changed_since(root, b)).transpose()?;
        let paths = ticket_scope.map(|list| {
            list.iter()
                .map(|p| {
                    p.trim()
                        .trim_start_matches("./")
                        .trim_end_matches('/')
                        .replace('\\', "/")
                })
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
        });
        let label = match (base, ticket_scope) {
            (Some(b), Some(_)) => Some(format!("changed since {b}, ticket scope")),
            (Some(b), None) => Some(format!("changed since {b}")),
            (None, Some(_)) => Some("ticket scope".to_owned()),
            (None, None) => None,
        };
        tracing::debug!(?label, "check scope resolved");
        Ok(Self {
            changed,
            paths,
            label,
        })
    }

    /// Whether a finding in `file` stays in view.
    fn keeps(&self, file: &str) -> bool {
        let in_changed = self.changed.as_ref().is_none_or(|set| set.contains(file));
        let in_paths = self.paths.as_ref().is_none_or(|paths| {
            paths.iter().any(|p| {
                file == p
                    || file
                        .strip_prefix(p.as_str())
                        .is_some_and(|r| r.starts_with('/'))
            })
        });
        in_changed && in_paths
    }

    /// Hide the findings outside the scope, record the scope on `report` and return the hidden count.
    // frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
    pub(crate) fn apply(&self, report: &mut CheckReport) -> usize {
        let Some(label) = &self.label else {
            return 0;
        };
        let before = report.findings.len();
        let files = &report.files;
        report.findings.retain(|f| match f.span {
            Some(span) => files.path(span.file).is_none_or(|p| self.keeps(p)),
            None => true,
        });
        report.scope = Some(label.clone());
        let hidden = before - report.findings.len();
        tracing::info!(scope = %label, hidden, "findings narrowed to the scope");
        hidden
    }
}

/// The files changed between the merge-base of `base` and `HEAD` and the work tree, relative to `root`.
// frob:ticket 01M9NMGR5R6MNS1ERN94A2NCW7
fn changed_since(root: &Path, base: &str) -> Result<BTreeSet<String>, CheckError> {
    let fail = |why: String| {
        CheckError::Base(format!(
            "cannot diff against `{base}`: {why}; give a ref that exists (for example `--base main`) or drop --base"
        ))
    };
    let repo = gob_git::Repo::discover(root).map_err(|e| fail(e.to_string()))?;
    let fork = repo
        .merge_base(base, "HEAD")
        .map_err(|e| fail(e.to_string()))?;
    let from = fork.map_or_else(
        || gob_git::TreeRef::Ref(base.to_owned()),
        gob_git::TreeRef::Oid,
    );
    let paths = repo
        .diff_names(&from, &gob_git::TreeRef::WorkTree)
        .map_err(|e| fail(e.to_string()))?;
    let prefix = prefix_of(root, repo.work_dir());
    Ok(paths
        .into_iter()
        .filter_map(|c| match &prefix {
            Some(p) => c.path.strip_prefix(p.as_str()).map(str::to_owned),
            None => Some(c.path),
        })
        .collect())
}

/// `root` below the work tree as a slash-terminated prefix; `None` when they coincide or are unrelated.
// frob:ticket 01MA3PAPGRH6EQNK7BRRW6N5KR
fn prefix_of(root: &Path, work_dir: Option<&Path>) -> Option<String> {
    let work = gob_fs::canonical(work_dir?).ok()?;
    let root = gob_fs::canonical(root).ok()?;
    let rel = root.strip_prefix(&work).ok()?;
    let text = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    (!text.is_empty()).then(|| format!("{text}/"))
}

#[cfg(test)]
mod tests {
    use super::Scope;

    fn scope(paths: &[&str]) -> Scope {
        Scope {
            changed: None,
            paths: Some(paths.iter().map(|s| (*s).to_owned()).collect()),
            label: Some("t".to_owned()),
        }
    }

    // frob:tests crates/crunk-check/src/scope.rs::Scope.keeps
    #[test]
    fn a_directory_scope_keeps_files_below_it_and_not_a_sibling_prefix() {
        let s = scope(&["styles"]);
        assert!(s.keeps("styles/a.css"));
        assert!(s.keeps("styles"));
        assert!(!s.keeps("styles2/a.css"));
    }
}
