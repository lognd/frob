//! `SCOPE001`: a diff touches paths outside the ticket's lease.

use gob_git::RelPath;
use gob_rules::{Finding, RuleDecl, RuleId, Severity};

use crate::model::Lease;
use crate::overlap::{ScopeMatcher, covers_foreign_fragments, glob_set, is_own_fragment};
use crate::rules::scope001::Scope001;

/// Whether `glob` has a comma outside `{...}`: a comma list typed as one glob, which matches nothing.
// frob:ticket 01M9Y10W8MJV0H7ZP07AT38MKH
fn has_top_level_comma(glob: &str) -> bool {
    let mut depth = 0usize;
    glob.chars().any(|c| match c {
        '{' => {
            depth += 1;
            false
        }
        '}' => {
            depth = depth.saturating_sub(1);
            false
        }
        ',' => depth == 0,
        _ => false,
    })
}

// frob:ticket 01M9GMSS4J471GWCC76VYDGZMP
// frob:ticket 01M9Y10W8MJV0H7ZP07AT38MKH
/// The `SCOPE001` message for `path`: the lease's globs (or that there are none) and the command that widens them.
fn outside_message(path: &str, lease: &Lease) -> String {
    let globs = if lease.scope.is_empty() {
        "no scope globs".to_owned()
    } else {
        lease.scope.join(", ")
    };
    let comma = if lease.scope.iter().any(|g| has_top_level_comma(g)) {
        "; a scope glob contains a comma, but it is one glob per --scope flag, so repeat the flag (or use `{a,b}` braces)"
    } else {
        ""
    };
    format!(
        "{path} is outside the scope lease of ticket {} ({globs}){comma}; widen it with `frob lease widen {} --glob '<glob>'` (or `--from-diff` for every file of the branch), or move the change",
        lease.ticket, lease.ticket
    )
}

/// `SCOPE001`: one finding per path of `diff_paths` outside `lease.scope` and not in `shared`.
///
/// The caller supplies the diff (`gob_git::Repo::diff_names` of the worktree
/// against the base). A scope glob that does not parse matches nothing.
pub fn scope001(diff_paths: &[RelPath], lease: &Lease, shared: &[String]) -> Vec<Finding> {
    let id: RuleId = Scope001::DEF
        .id
        .parse()
        .unwrap_or_else(|e| unreachable!("declaration validates the id: {e}"));
    let scope: Vec<_> = lease
        .scope
        .iter()
        .filter(|g| {
            let skip = covers_foreign_fragments(g);
            if skip {
                tracing::warn!(ticket = %lease.ticket, glob = %g, "scope glob covering other tickets' fragments ignored");
            }
            !skip
        })
        .filter_map(|g| match ScopeMatcher::new(g) {
            Ok(m) => Some(m),
            Err(e) => {
                tracing::warn!(ticket = %lease.ticket, error = %e, "scope glob ignored");
                None
            }
        })
        .collect();
    let shared = glob_set(shared).unwrap_or_else(|e| {
        tracing::warn!(error = %e, "shared globs ignored");
        gob_walk::PatternSet::empty()
    });
    diff_paths
        .iter()
        .filter(|p| {
            !scope.iter().any(|m| m.is_match(p.as_str()))
                && !shared.is_match(p.as_str())
                && !is_own_fragment(p.as_str(), lease.ticket)
        })
        .map(|p| {
            tracing::debug!(path = %p, ticket = %lease.ticket, "SCOPE001 finding");
            Finding::new(
                id.clone(),
                Severity::Error,
                None,
                outside_message(p.as_str(), lease),
                p.as_str(),
            )
        })
        .collect()
}
