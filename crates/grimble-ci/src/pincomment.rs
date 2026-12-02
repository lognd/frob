//! CI017: the version comment beside a SHA-pinned `uses:`.
//!
//! A pin is only reviewable when the trailing comment names the version it stands for
//! (`@<sha> # v4.1.2`). The parsed workflow drops comments, so this rule reads the `uses:` lines of
//! the text, keeps those that the parsed tree also holds, and judges each pin: the comment must
//! exist and name a version, and across the repository one `action@sha` must not carry two
//! versions nor one `action` version two commit SHAs.

// frob:ticket 01M5F010QB00AR00D4HYVYYPWH

use std::collections::{BTreeMap, HashMap, HashSet};

use gob_rules::Severity;

use crate::finding::fire;
use crate::supply::{all_uses, is_local, is_sha};
use crate::workflow::Workflow;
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

/// The `uses:` value and trailing comment of one workflow line, `None` for any other line.
fn split_uses_line(line: &str) -> Option<(&str, Option<&str>)> {
    let mut rest = line.trim_start();
    while let Some(after) = rest.strip_prefix("- ") {
        rest = after.trim_start();
    }
    let value = rest.strip_prefix("uses:")?;
    let (value, comment) = match value.find(" #") {
        Some(at) => (&value[..at], Some(value[at + 2..].trim())),
        None => (value, None),
    };
    Some((value.trim().trim_matches(['"', '\'']), comment))
}

/// Every SHA-pinned external `uses:` line of `wf` that the parsed tree also holds.
fn pins_of(wf: &Workflow<'_>) -> Vec<Pin> {
    let jobs = wf.jobs();
    let held: HashSet<&str> = all_uses(&jobs).into_iter().map(|(_, u)| u.trim()).collect();
    let mut seen: HashMap<(String, String), usize> = HashMap::new();
    let mut found = Vec::new();
    let mut offset = 0;
    for line in wf.text.split_inclusive('\n') {
        let range = (offset, offset + line.trim_end_matches(['\n', '\r']).len());
        offset += line.len();
        let Some((value, comment)) = split_uses_line(line) else {
            continue;
        };
        let Some((action, sha)) = value.split_once('@') else {
            continue;
        };
        if is_local(value)
            || value.starts_with("docker://")
            || !is_sha(sha)
            || !held.contains(value)
        {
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
            comment: comment.map(str::to_owned),
            range,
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
    let pins: Vec<Pin> = workflows.iter().flat_map(pins_of).collect();
    let mut out: Vec<Verdict> = pins.iter().filter_map(unversioned).collect();
    out.extend(conflicts(&pins));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_words() {
        assert_eq!(version_of("v4.1.2"), Some("v4.1.2"));
        assert_eq!(version_of("tag v4"), Some("v4"));
        assert_eq!(version_of("4.1"), Some("4.1"));
        assert_eq!(version_of("latest"), None);
        assert_eq!(version_of(""), None);
    }

    #[test]
    fn uses_lines_split_value_and_comment() {
        assert_eq!(
            split_uses_line("      - uses: a/b@abc # v1"),
            Some(("a/b@abc", Some("v1")))
        );
        assert_eq!(
            split_uses_line("    uses: \"a/b@c\""),
            Some(("a/b@c", None))
        );
        assert_eq!(split_uses_line("      - run: echo uses: x"), None);
    }
}
