//! CI017: the version comment beside a SHA-pinned `uses:`.
//!
//! A pin is only reviewable when the trailing comment names the version it stands for
//! (`@<sha> # v4.1.2`). The value tree drops comments, so this rule walks the YAML syntax tree
//! (`jobs.<id>.uses`, `jobs.<id>.steps[].uses`; quoted keys, flow style, aliases, folded and block
//! scalars are the grammar's business, not text matching) and judges each pin: the comment must
//! exist and name a version, and across the repository one `action@sha` must not carry two
//! versions nor one `action` version two commit SHAs.

// frob:ticket 01M5F010QB00AR00D4HYVYYPWH

use std::collections::{BTreeMap, HashMap};

use gob_rules::Severity;
use tree_sitter::Node;

use crate::finding::{fire, parse_failed};
use crate::supply::{is_local, is_sha};
use crate::workflow::Workflow;
use crate::yamltree::{Doc, parse_yaml};
use grimble_verdict::Verdict;

/// Rule id: a SHA-pinned `uses:` whose trailing comment is missing, names no version or disagrees
/// with another pin.
pub const CI017: &str = "CI017";

/// One SHA-pinned external `uses:` line of a workflow.
pub(crate) struct Pin {
    /// Repo-relative path of the workflow.
    path: String,
    /// The action (lowercase `owner/name[/path]`).
    action: String,
    /// The pinned commit SHA (lowercase).
    sha: String,
    /// The trailing comment text, if there is one.
    comment: Option<String>,
    /// The byte range of the line.
    range: (usize, usize),
    /// How many earlier lines of the same file pin the same `action@sha`; keeps anchors distinct.
    nth: usize,
}

impl Pin {
    /// The anchor of a finding of `kind` at this pin; the first line of an `action@sha` keeps the bare form.
    fn anchor(&self, kind: &str) -> String {
        let base = format!("{}:{}@{}:{kind}", self.path, self.action, self.sha);
        if self.nth == 0 {
            base
        } else {
            format!("{base}:{}", self.nth)
        }
    }
}

/// The version word of a comment: the first word that starts (after an optional `v`) with a digit.
fn version_of(comment: &str) -> Option<&str> {
    comment.split_whitespace().find(|w| {
        w.strip_prefix(['v', 'V'])
            .unwrap_or(w)
            .starts_with(|c: char| c.is_ascii_digit())
    })
}

/// One `uses:` value of the syntax tree with where it sits and the comment beside it.
struct Site<'t> {
    /// The value, as the scalar it spells.
    value: String,
    /// The trailing comment text, if there is one.
    comment: Option<&'t str>,
    /// The byte offset of the pair, which orders sites and tells an aliased one from its copy.
    at: usize,
    /// The byte range of the line holding the pair.
    line: (usize, usize),
}

// frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
/// The `uses:` of the mapping at `map` (a job or a step); `None` when it has none or it is no scalar.
fn site_of<'t>(doc: &Doc<'t>, map: Node<'t>) -> Option<Site<'t>> {
    let entry = doc.entry(map, "uses")?;
    let value = entry.value?;
    let at = entry.pair.start_byte();
    Some(Site {
        value: doc.scalar(value)?,
        comment: doc.trailing_comment(value),
        at,
        line: doc.line_at(at),
    })
}

// frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
/// Every `uses:` of `jobs.<id>` (a reusable-workflow call) and `jobs.<id>.steps[]`, read from the
/// syntax tree.
fn sites_of<'t>(doc: &Doc<'t>) -> Vec<Site<'t>> {
    let mut found = Vec::new();
    let jobs = doc
        .root()
        .and_then(|root| doc.entry(root, "jobs"))
        .and_then(|e| e.value)
        .and_then(|v| doc.content(v));
    let Some(jobs) = jobs else {
        return found;
    };
    for job in doc.entries(jobs) {
        let Some(job) = job.value.and_then(|v| doc.content(v)) else {
            continue;
        };
        found.extend(site_of(doc, job));
        let steps = doc
            .entry(job, "steps")
            .and_then(|e| e.value)
            .and_then(|v| doc.content(v));
        for step in steps.map(Doc::items).unwrap_or_default() {
            found.extend(doc.content(step).and_then(|m| site_of(doc, m)));
        }
    }
    found.sort_by_key(|s| s.at);
    found.dedup_by_key(|s| s.at);
    found
}

// frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
/// Every SHA-pinned external `uses:` of `wf`, read from its YAML syntax tree; an Unresolved finding
/// (never a silent pass) when the grammar cannot build the tree.
fn pins_of(wf: &Workflow<'_>) -> Result<Vec<Pin>, Box<Verdict>> {
    let tree = parse_yaml(wf.text).map_err(|reason| {
        Box::new(parse_failed(
            CI017,
            wf.path,
            &format!("its syntax tree: {reason}"),
        ))
    })?;
    Ok(pins_in(wf, &Doc::new(wf.text, &tree)))
}

// frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
/// Every SHA-pinned external `uses:` site of `doc`, the syntax tree of `wf`.
fn pins_in(wf: &Workflow<'_>, doc: &Doc<'_>) -> Vec<Pin> {
    let mut seen: HashMap<(String, String), usize> = HashMap::new();
    let mut found = Vec::new();
    for site in sites_of(doc) {
        let value = site.value.trim();
        let Some((action, sha)) = value.split_once('@') else {
            continue;
        };
        if is_local(value) || value.starts_with("docker://") || !is_sha(sha) {
            continue;
        }
        let action = action.trim().to_ascii_lowercase();
        let sha = sha.to_ascii_lowercase();
        let count = seen.entry((action.clone(), sha.clone())).or_insert(0);
        let nth = *count;
        *count += 1;
        found.push(Pin {
            path: wf.path.to_owned(),
            action,
            sha,
            comment: site.comment.map(str::to_owned),
            range: site.line,
            nth,
        });
    }
    found
}

/// The finding for a pin whose comment is missing or names no version.
fn unversioned(pin: &Pin) -> Option<Verdict> {
    let message = match pin.comment.as_deref() {
        None => format!(
            "`{}@{}` is pinned without a trailing comment; add the version it stands for, as `# v1.2.3`",
            pin.action, pin.sha
        ),
        Some(c) if version_of(c).is_none() => format!(
            "the comment `# {c}` beside `{}@{}` names no version; write the version the SHA stands for, as `# v1.2.3`",
            pin.action, pin.sha
        ),
        Some(_) => return None,
    };
    Some(fire(
        CI017,
        Severity::Error,
        (&pin.path, pin.range),
        message,
        pin.anchor("pin-comment"),
    ))
}

/// The findings for pins that disagree with an earlier pin of the same repository.
fn conflicts(pins: &[Pin]) -> Vec<Verdict> {
    let mut by_sha: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let mut by_version: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let mut out = Vec::new();
    for pin in pins {
        let Some(version) = pin.comment.as_deref().and_then(version_of) else {
            continue;
        };
        let same_sha = *by_sha
            .entry((pin.action.as_str(), pin.sha.as_str()))
            .or_insert(version);
        let same_version = *by_version
            .entry((pin.action.as_str(), version))
            .or_insert(pin.sha.as_str());
        let message = if same_sha != version {
            format!(
                "`{}@{}` is labelled `{version}` here and `{same_sha}` elsewhere; one commit has one version",
                pin.action, pin.sha
            )
        } else if same_version != pin.sha {
            format!(
                "`{}` `{version}` is pinned to `{}` here and `{same_version}` elsewhere; pin one commit per version",
                pin.action, pin.sha
            )
        } else {
            continue;
        };
        out.push(fire(
            CI017,
            Severity::Error,
            (&pin.path, pin.range),
            message,
            pin.anchor("pin-conflict"),
        ));
    }
    out
}

/// Findings of CI017 over every parsed workflow of the repository.
pub(crate) fn check(workflows: &[Workflow<'_>]) -> Vec<Verdict> {
    let (read, unread): (Vec<_>, Vec<_>) = workflows.iter().map(pins_of).partition(Result::is_ok);
    let pins: Vec<Pin> = read
        .into_iter()
        .flat_map(Result::unwrap_or_default)
        .collect();
    let mut out: Vec<Verdict> = pins.iter().filter_map(unversioned).collect();
    out.extend(conflicts(&pins));
    out.extend(unread.into_iter().filter_map(Result::err).map(|v| *v));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_rules::UnresolvedReason;

    #[test]
    fn version_words() {
        assert_eq!(version_of("v4.1.2"), Some("v4.1.2"));
        assert_eq!(version_of("tag v4"), Some("v4"));
        assert_eq!(version_of("4.1"), Some("4.1"));
        assert_eq!(version_of("latest"), None);
        assert_eq!(version_of(""), None);
    }

    /// A 40-hex SHA for the fixtures.
    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    /// The `(action, comment)` of every pin of the workflow text `body`.
    fn pins(body: &str) -> Vec<(String, Option<String>)> {
        let wf = Workflow::parse(".github/workflows/x.yml", body).expect("parses");
        pins_of(&wf)
            .unwrap_or_default()
            .into_iter()
            .map(|p| (p.action, p.comment))
            .collect()
    }

    /// One pin of `a/b` carrying the comment `v1`.
    fn one_pin() -> Vec<(String, Option<String>)> {
        vec![("a/b".to_owned(), Some("v1".to_owned()))]
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::check
    #[test]
    fn a_workflow_whose_syntax_tree_cannot_be_built_is_unresolved_not_clean() {
        let body = format!(
            "# {}\njobs:\n  j:\n    steps:\n      - uses: a/b@{SHA}\n",
            "x".repeat(3 * 1024 * 1024)
        );
        let wf = Workflow::parse(".github/workflows/big.yml", &body).expect("value tree parses");
        let out = check(&[wf]);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].rule, CI017);
        assert_eq!(out[0].severity, Severity::Unresolved);
        assert_eq!(out[0].reason, Some(UnresolvedReason::ParseFailed));
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn a_plain_step_pin_and_its_comment_are_read() {
        let body = format!("jobs:\n  j:\n    steps:\n      - uses: a/b@{SHA} # v1\n");
        assert_eq!(pins(&body), one_pin());
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn a_quoted_key_is_still_the_uses_key() {
        let body = format!("jobs:\n  j:\n    steps:\n      - \"uses\": 'a/b@{SHA}' # v1\n");
        assert_eq!(pins(&body), one_pin());
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn flow_style_steps_are_read() {
        let body = format!("jobs:\n  j:\n    steps:\n      - {{uses: a/b@{SHA}, name: x}}\n");
        assert_eq!(pins(&body), vec![("a/b".to_owned(), None)]);
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn a_folded_value_keeps_its_comment() {
        let body = format!("jobs:\n  j:\n    steps:\n      - uses:\n          a/b@{SHA} # v1\n");
        assert_eq!(pins(&body), one_pin());
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn a_reusable_workflow_call_is_a_pin() {
        let body = format!("jobs:\n  j:\n    uses: a/b/.github/workflows/w.yml@{SHA} # v1\n");
        assert_eq!(
            pins(&body),
            vec![(
                "a/b/.github/workflows/w.yml".to_owned(),
                Some("v1".to_owned())
            )]
        );
    }

    // frob:ticket 01M9B4KE25ZW6MASBWCP4FX15F
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn a_uses_line_inside_a_block_scalar_is_data() {
        let body = format!(
            "jobs:\n  j:\n    steps:\n      - run: |\n          cat <<EOF\n          uses: a/b@{SHA}\n          EOF\n"
        );
        assert!(pins(&body).is_empty());
    }

    // frob:ticket 01M9B4KE25ZW6MASBWCP4FX15F
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn a_uses_key_under_with_is_not_a_step_uses() {
        let body = format!(
            "jobs:\n  j:\n    steps:\n      - run: x\n        with:\n          uses: a/b@{SHA}\n"
        );
        assert!(pins(&body).is_empty());
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn an_aliased_step_is_one_pin() {
        let body = format!(
            "jobs:\n  j:\n    steps:\n      - &s\n        uses: a/b@{SHA} # v1\n      - *s\n"
        );
        assert_eq!(pins(&body), one_pin());
    }

    // frob:ticket 01M9B4KD3NEFD3THVSN98G6DB8
    // frob:tests crates/grimble-ci/src/pincomment.rs::pins_of
    #[test]
    fn a_hex_escaped_value_is_resolved() {
        let body = format!("jobs:\n  j:\n    steps:\n      - uses: \"a/b\\x40{SHA}\" # v1\n");
        assert_eq!(pins(&body), one_pin());
    }
}
