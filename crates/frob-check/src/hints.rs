//! What a failing `check` points at: per rule the command that fixes it or explains it, and the
//! adoption gaps as a footer (docs/design/shared/discoverability.md section 5, slice DS15).

// frob:ticket 01MA5Z1BXFPVAFCVBA1BM34T31

use gob_check::CheckReport;
use gob_diagnostics::RemedyCommand;
use gob_rules::{Applicability, Finding};

use crate::adoption::Gap;

/// Most rules the text view lists; the rest are reached through `frob explain <rule>`.
const MAX_HINTS: usize = 8;

/// The command for one finding's rule: `check --fix --only RULE` when an edit is attached,
/// else `explain RULE`.
// frob:ticket 01MA5Z1BXFPVAFCVBA1BM34T31
pub(crate) fn command_for(finding: &Finding) -> RemedyCommand {
    let rule = finding.rule.as_str();
    if let Some(command) = hand_move_command(finding) {
        return command;
    }
    let fixable = finding
        .fix
        .as_ref()
        .is_some_and(|fix| fix.applicability != Applicability::Manual);
    if fixable {
        RemedyCommand::new("frob", "check")
            .switch("fix")
            .flag("only", rule)
    } else {
        RemedyCommand::new("frob", "explain").arg(rule)
    }
}

/// `frob refactor move FROM TO` for a `REFAC001` finding, read back from its message.
// frob:ticket 01MADZ3SHRASDMFHKCJHR1CP8Y
fn hand_move_command(finding: &Finding) -> Option<RemedyCommand> {
    if finding.rule.as_str() != "REFAC001" {
        return None;
    }
    let (from, to) = gob_rules::move_command_words(&finding.message)?;
    Some(
        RemedyCommand::new("frob", "refactor")
            .arg("move")
            .arg(&from)
            .arg(&to),
    )
}

/// The command a failing gate leads with: that of the first finding that fails it, else the first.
// frob:ticket 01MA5Z1BXFPVAFCVBA1BM34T31
pub(crate) fn first_command(report: &CheckReport) -> Option<RemedyCommand> {
    let first = report
        .findings
        .iter()
        .find(|f| crate::verb::blocking(report, f))
        .or_else(|| report.findings.first())?;
    Some(command_for(first))
}

/// One line per distinct rule, in finding order: `RULE: <command>`.
// frob:ticket 01MA5Z1BXFPVAFCVBA1BM34T31
fn rule_lines(findings: &[Finding]) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut lines = Vec::new();
    for finding in findings {
        if !seen.insert(finding.rule.as_str()) {
            continue;
        }
        if lines.len() == MAX_HINTS {
            lines.push("more rules: frob explain <rule>".to_owned());
            break;
        }
        lines.push(format!(
            "{}: {}",
            finding.rule.as_str(),
            command_for(finding).render()
        ));
    }
    lines
}

/// The text view's closing block: a fix or `explain` command per rule, then one line per gap.
// frob:ticket 01MA5Z1BXFPVAFCVBA1BM34T31
pub(crate) fn footer(report: &CheckReport, gaps: &[Gap]) -> Vec<String> {
    let mut out = Vec::new();
    let rules = rule_lines(&report.findings);
    if !rules.is_empty() {
        out.push("fix or learn, per rule:".to_owned());
        out.extend(rules.into_iter().map(|l| format!("  {l}")));
    }
    if !gaps.is_empty() {
        out.push("not yet adopted (never gated):".to_owned());
        out.extend(
            gaps.iter()
                .map(|g| format!("  {}: {} -> {}", g.rule, g.fact, g.run)),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_rules::{Fix, FixKind, Severity};

    fn finding(rule: &str, applicability: Option<Applicability>) -> Finding {
        let f = Finding::new(
            rule.parse().expect("rule id"),
            Severity::Error,
            None,
            "m",
            "a",
        );
        match applicability {
            Some(applicability) => f.with_fix(Fix {
                kind: FixKind::Deterministic,
                applicability,
                title: "t".to_owned(),
                edits: Vec::new(),
            }),
            None => f,
        }
    }

    // frob:tests crates/frob-check/src/hints.rs::command_for
    #[test]
    fn a_rule_with_no_fix_is_explained() {
        let c = command_for(&finding("DOC001", None));
        assert_eq!(c.render(), "frob explain DOC001");
    }

    // frob:tests crates/frob-check/src/hints.rs::command_for
    // frob:tests crates/frob-check/src/hints.rs::hand_move_command
    #[test]
    fn a_hand_made_move_is_offered_as_the_exact_refactor_command() {
        let message = "moved; run `frob refactor move src/a.rs src/b.rs` now";
        let f = Finding::new(
            "REFAC001".parse().expect("rule id"),
            Severity::Error,
            None,
            message,
            "a",
        );
        assert_eq!(
            command_for(&f).render(),
            "frob refactor move src/a.rs src/b.rs"
        );
        assert_eq!(
            command_for(&finding("REFAC001", None)).render(),
            "frob explain REFAC001"
        );
    }

    // frob:tests crates/frob-check/src/hints.rs::command_for
    #[test]
    fn a_rule_with_a_manual_fix_is_explained() {
        let manual = command_for(&finding("DOC001", Some(Applicability::Manual)));
        assert_eq!(manual.verb_path(), "explain");
    }

    // frob:tests crates/frob-check/src/hints.rs::command_for
    #[test]
    fn a_rule_with_an_edit_fix_is_applied() {
        let edit = command_for(&finding("DOC001", Some(Applicability::Machine)));
        assert_eq!(edit.render(), "frob check --fix --only DOC001");
    }

    // frob:tests crates/frob-check/src/hints.rs::rule_lines
    #[test]
    fn a_rule_is_listed_once() {
        let one = rule_lines(&[finding("DOC001", None), finding("DOC001", None)]);
        assert_eq!(one, vec!["DOC001: frob explain DOC001".to_owned()]);
    }

    // frob:tests crates/frob-check/src/hints.rs::rule_lines
    #[test]
    fn the_rule_list_is_capped() {
        let many: Vec<Finding> = (1..=12)
            .map(|n| finding(&format!("DOC{n:03}"), None))
            .collect();
        let lines = rule_lines(&many);
        assert_eq!(lines.len(), MAX_HINTS + 1);
        assert_eq!(
            lines.last().map(String::as_str),
            Some("more rules: frob explain <rule>")
        );
    }
}
