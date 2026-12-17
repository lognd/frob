//! Review comments (`design/review/*.toml`): anchored notes a reviewer leaves on a screen.
//!
//! Each file holds `[[comment]]` rows. A comment names a screen and, optionally, one of its
//! states (the anchor). An open blocking comment stops `crunk handoff ready ID`; a comment whose
//! anchor no longer names a state is orphaned and never blocks (crunk.md 5, 8).

// frob:ticket 01M5XCZ18GTA7MKKF4Z0MD95W3

use std::collections::HashSet;
use std::path::Path;

use serde::Deserialize;

/// Directory under the project root holding review comment files.
pub const REVIEW_DIR: &str = "design/review";

/// Whether a comment still needs an answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommentStatus {
    /// Not yet answered.
    #[default]
    Open,
    /// Answered; it no longer blocks.
    Resolved,
}

/// One anchored review comment (`[[comment]]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Comment {
    /// Stable comment id, unique within the project.
    pub id: String,
    /// The screen the comment is on.
    pub screen: String,
    /// The state id the comment is anchored to; the whole screen when absent.
    #[serde(default)]
    pub anchor: Option<String>,
    /// What the reviewer said.
    #[serde(default)]
    pub body: String,
    /// True when the comment must be resolved before handoff.
    #[serde(default)]
    pub blocking: bool,
    /// Open or resolved.
    #[serde(default)]
    pub status: CommentStatus,
}

impl Comment {
    /// Whether this comment, still open, would stop a handoff were its anchor live.
    #[must_use]
    pub fn is_open_blocking(&self) -> bool {
        self.blocking && self.status == CommentStatus::Open
    }

    /// Whether the anchor names no state of the screen whose state ids are `states`.
    #[must_use]
    pub fn is_orphaned(&self, states: &[&str]) -> bool {
        self.anchor.as_deref().is_some_and(|a| !states.contains(&a))
    }
}

/// The on-disk shape of one review file.
#[derive(Debug, Default, Deserialize)]
struct ReviewFile {
    #[serde(default)]
    comment: Vec<Comment>,
}

/// Parse one review file's text into its comments.
///
/// # Errors
/// The text is not TOML or not the review schema.
pub fn parse_review_file(text: &str) -> Result<Vec<Comment>, String> {
    let file: ReviewFile = toml_edit::de::from_str(text).map_err(|e| e.to_string())?;
    Ok(file.comment)
}

/// Read every `<root>/design/review/*.toml`, sorted by path; a missing directory yields none.
///
/// Returns the comments and one problem string per unreadable or invalid file, per non-UTF-8 or
/// over-cap file and per repeated comment id. A caller deciding a handoff must treat any problem
/// as undecided: a dropped file may hold blocking comments.
#[must_use]
pub fn load_comments(root: &Path) -> (Vec<Comment>, Vec<String>) {
    let dir = root.join(REVIEW_DIR);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        tracing::debug!("no review directory");
        return (Vec::new(), Vec::new());
    };
    let names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "toml"))
        .collect();
    let (names, left_out) = crate::read_file::cap_names(names);
    let mut comments: Vec<Comment> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut problems = Vec::new();
    if left_out > 0 {
        problems.push(format!(
            "{REVIEW_DIR}: {}",
            crate::read_file::left_out_message(left_out)
        ));
    }
    let mut budget = crate::read_file::ByteBudget::for_dir();
    for name in names {
        let rel = format!("{REVIEW_DIR}/{name}");
        let text = match crate::read_file::read_design_file(&dir.join(&name)) {
            Ok(t) => t,
            Err(err) => {
                problems.push(format!("{rel}: unreadable: {err}"));
                continue;
            }
        };
        if !budget.take(text.len()) {
            problems.push(format!(
                "{rel}: {}",
                crate::read_file::over_budget_message()
            ));
            continue;
        }
        match parse_review_file(&text) {
            Ok(rows) => {
                for c in rows {
                    if seen.insert(c.id.clone()) {
                        comments.push(c);
                    } else {
                        problems.push(format!("{rel}: duplicate comment id `{}`", c.id));
                    }
                }
            }
            Err(err) => problems.push(format!("{rel}: invalid: {err}")),
        }
    }
    tracing::debug!(
        count = comments.len(),
        problems = problems.len(),
        "loaded review comments"
    );
    (comments, problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str =
        "[[comment]]\nid = \"c1\"\nscreen = \"home\"\nanchor = \"default\"\nblocking = true\n";

    // frob:tests Comment.is_open_blocking
    #[test]
    fn a_parsed_blocking_comment_defaults_to_open() {
        let c = parse_review_file(TEXT).unwrap().remove(0);
        assert!(c.is_open_blocking());
    }

    // frob:tests Comment.is_orphaned
    #[test]
    fn an_anchor_outside_the_states_is_orphaned() {
        let c = parse_review_file(TEXT).unwrap().remove(0);
        assert!(c.is_orphaned(&["other"]));
    }
}
