//! `explain flow NAME`, the part that needs the binding: the crossing, the unused operands, the
//! approval and the claims that read the flow (flows-v2.md 7).
//!
//! The declared shape (verb, labels, `only`, `surface`) is `grimble_model::explain_view::flow`, which
//! reads the model alone. This file appends what the bind measured (`grimble_bind::flow_view`) and
//! joins the check's CLAIM001 and CLAIM003 findings, so a dependency claim is called `proven` only
//! when nothing the check or the bind found stands against it.

// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V

use std::path::Path;

use gob_cli::CliError;
use grimble_bind::flow_view::FlowView;

/// True when `anchor` (`flow/ui.api`) is the flow `name`, by full name or last segment.
fn is_flow(anchor: &str, name: &str) -> bool {
    let full = anchor.strip_prefix("flow/").unwrap_or(anchor);
    full == name || full.rsplit('.').next() == Some(name)
}

/// The lines the binding adds to the declared page. `pending` is the approval the flow waits for, if
/// any; `proven(anchor, text)` is true when the claim is proven and nothing stands against it.
// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
pub(crate) fn lines(
    view: &FlowView,
    pending: Option<&str>,
    proven: &dyn Fn(&str, &str) -> bool,
) -> Vec<String> {
    let mut out = Vec::new();
    let hidden = if view.hidden {
        "; an edge of the subject cannot be placed and could add to it"
    } else {
        ""
    };
    if view.crossing == 0 {
        out.push(format!(
            "crossing: no Must edge from the subject's code into the object's{hidden}"
        ));
    } else {
        out.push(format!(
            "crossing: {} Must edge(s), width {} distinct unit(s){hidden}",
            view.crossing, view.width
        ));
        out.extend(view.sites.iter().map(|s| format!("  at {s}")));
    }
    if !view.operands.is_empty() {
        let source = if view.source == "only" {
            "only"
        } else {
            "the object's surface"
        };
        out.push(format!("allowed ({source}):"));
        for o in &view.operands {
            let mark = match (o.used, view.hidden) {
                (true, _) => "used",
                (false, true) => "unused here (an unplaced edge may use it)",
                (false, false) => "unused (FLOW008 when it stays so; remove it)",
            };
            out.push(format!("  {}: {mark}", o.text));
        }
    }
    out.push(match pending {
        Some(kind) => format!(
            "approval: {kind} and not approved; a reviewer runs `grimble approve flows` (judged as if absent until then)"
        ),
        None => "approval: none pending".to_owned(),
    });
    if view.read_by.is_empty() {
        out.push("claims: none reads this flow".to_owned());
    } else {
        out.push("claims that read it:".to_owned());
        for c in &view.read_by {
            let state = if proven(&c.anchor, &c.text) {
                "proven on E1, owes no evidence"
            } else {
                "owes its evidence (class C unless another premise proves it)"
            };
            out.push(format!("  {}: {state}", c.text));
        }
    }
    out.push("next: `grimble explain layers` ranks the graph; `grimble explain CLAIM001` and `FLOW008` say how to fix a finding; `grimble approve flows` records an approval".to_owned());
    out
}

/// `explain flow NAME`: the declared page, then the measured lines; a usage error for an unknown flow.
// frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
pub(crate) fn rows(root: &Path, name: &str) -> Result<Vec<String>, CliError> {
    let files = grimble_check::read_repo_models(root).map_err(crate::workspace::check_error)?;
    let mut rows = grimble_model::explain_view::flow(&files, name)
        .ok_or_else(|| {
            CliError::Usage(format!(
                "here: `grimble explain flow {name}`\nwants: the name of a declared flow, in full (`ui.api`) or by its last segment\ngot: no flow named `{name}` in the model\nfix: write the name of a `flow NAME : A verb B {{ ... }}` item of the model\nsee: `grimble explain layers` for the nodes, docs/design/grimble/flows-v2.md section 7"
            ))
        })?;
    let options = grimble_check::CheckOptions {
        skip_telemetry: true,
        ..grimble_check::CheckOptions::default()
    };
    let run = grimble_check::run(root, &options).map_err(crate::workspace::check_error)?;
    let bound = grimble_check::bind_repo(root).map_err(crate::workspace::check_error)?;
    let Some((anchor, view)) = bound.flow_views.iter().find(|(a, _)| is_flow(a, name)) else {
        rows.push(
            "crossing: not measured (the flow joins no two distinct resolved nodes)".to_owned(),
        );
        return Ok(rows);
    };
    let pending = bound
        .flows
        .iter()
        .find(|p| p.flows.contains(anchor))
        .map(|p| match p.kind {
            grimble_bind::flow_approval::Kind::Added => "new",
            grimble_bind::flow_approval::Kind::Widened => "widened",
        });
    let against = |text: &str| {
        run.report.findings.iter().any(|f| {
            matches!(f.rule.to_string().as_str(), "CLAIM001" | "CLAIM003")
                && f.message.contains(text)
        })
    };
    let proven = |claim: &str, text: &str| bound.proven_claims.contains(claim) && !against(text);
    rows.extend(lines(view, pending, &proven));
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use grimble_bind::flow_view::{OperandUse, ReadBy};

    // frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
    #[test]
    fn marks_unused_operands_and_the_claims_that_read_the_flow() {
        let view = FlowView {
            crossing: 2,
            sites: vec!["src/a.rs:3: a -> b".to_owned()],
            width: 1,
            source: "only",
            operands: vec![
                OperandUse {
                    text: "src/b/x.rs::f".to_owned(),
                    used: true,
                },
                OperandUse {
                    text: "src/b/y.rs::g".to_owned(),
                    used: false,
                },
            ],
            hidden: false,
            read_by: vec![ReadBy {
                anchor: "claim/c".to_owned(),
                text: "never a depends on z".to_owned(),
                proven: false,
            }],
        };
        let got = lines(&view, Some("widened"), &|_, _| true).join("\n");
        assert!(got.contains("2 Must edge(s), width 1"), "{got}");
        assert!(got.contains("src/b/x.rs::f: used"), "{got}");
        assert!(got.contains("src/b/y.rs::g: unused (FLOW008"), "{got}");
        assert!(got.contains("widened and not approved"), "{got}");
        assert!(got.contains("proven on E1, owes no evidence"), "{got}");
        let got = lines(&view, None, &|_, _| false).join("\n");
        assert!(got.contains("approval: none pending"), "{got}");
        assert!(got.contains("owes its evidence"), "{got}");
    }

    // frob:ticket 01MBB9RKR7KR81HMRX2DM4895V
    #[test]
    fn an_unplaced_edge_softens_unused_and_an_empty_crossing_says_so() {
        let view = FlowView {
            hidden: true,
            operands: vec![OperandUse {
                text: "s".to_owned(),
                used: false,
            }],
            source: "surface",
            ..FlowView::default()
        };
        let got = lines(&view, None, &|_, _| false).join("\n");
        assert!(got.contains("no Must edge"), "{got}");
        assert!(got.contains("an unplaced edge may use it"), "{got}");
        assert!(got.contains("claims: none reads this flow"), "{got}");
    }
}
