//! The data and text of `grimble status --view vmodel` (vmodel-v2.md 5.1, 9.2).

// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT

use std::collections::BTreeMap;

use grimble_bind::vmodel_status::VReport;
use schemars::JsonSchema;
use serde::Serialize;

/// The vmodel v2 slice 1 report (`status --view vmodel`).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VmodelData {
    /// One row per need.
    pub needs: Vec<VmodelNeed>,
    /// Every node with its parents, children and evidence state.
    pub nodes: Vec<VmodelNode>,
    /// Advisory findings (VMOD001, VMOD004); they never fail a run.
    pub findings: Vec<VmodelFindingRow>,
    /// With `[vmodel] narrow_via_children` off: the nodes that would change state if it were on.
    pub would_flip: Vec<VmodelFlip>,
}

/// A node whose state `[vmodel] narrow_via_children` would change.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VmodelFlip {
    /// The node.
    pub node: String,
    /// Its state now.
    pub from: String,
    /// Its state with narrowing on.
    pub to: String,
}

/// The coverage row of one need.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VmodelNeed {
    /// The need.
    pub need: String,
    /// Requirements under it, through nesting.
    pub reqs: usize,
    /// Requirements that are not draft.
    pub specified: usize,
    /// Requirements with a design under them.
    pub designed: usize,
    /// Requirements with a component whose own evidence is bound.
    pub built: usize,
    /// Requirements at `bound` or stronger ("bound, never run" until a run record exists).
    pub bound: usize,
    /// Requirements at `verified`.
    pub verified: usize,
    /// Requirements per state word.
    pub by_state: BTreeMap<String, usize>,
    /// Requirements with no own evidence.
    pub via_children: usize,
}

/// One evidence item and its state.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VmodelItem {
    /// The selector or ref as written.
    pub item: String,
    /// `missing`, `stub`, `planned`, `stale`, `bound` or `verified`.
    pub state: String,
    /// With `[[evidence.runner]]` declared, the runner functions whose cases the item covers, one counted item each.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub runners: Vec<String>,
}

/// One node of the checked graph.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VmodelNode {
    /// The node id.
    pub id: String,
    /// `vmodel` or `planning`.
    pub origin: String,
    /// The v1 level, or `goal`, `scenario`, `impl`, `page`, `waypoint`, `flow`, `contract`.
    pub level: String,
    /// What it owes as an owner: its V-model level, paired test level and required reach level.
    pub owes: VmodelOwes,
    /// `need`, `requirement` or `design`.
    pub kind: String,
    /// `draft`, `accepted` or `retired`.
    pub status: String,
    /// The nodes it satisfies.
    pub parents: Vec<String>,
    /// The nodes that satisfy it.
    pub children: Vec<String>,
    /// Its own evidence.
    pub evidence: Vec<VmodelItem>,
    /// The weakest own state, when it has own evidence.
    pub own: Option<String>,
    /// The weakest child state, when it has children.
    pub children_state: Option<String>,
    /// The node state: the weakest of own and children.
    pub state: String,
    /// True when it has no own evidence and takes its children's state.
    pub via_children: bool,
    /// The declaring file.
    pub file: String,
}

/// The level an owner's evidence is owed at (evidence-strength.md 2.1).
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VmodelOwes {
    /// The V-model level the owner reads as.
    pub level: String,
    /// The paired test level.
    pub test_level: String,
    /// The reach level an item must have to count: `none`, `acceptance`, `system`, `subsystem`
    /// or `component`. `none` owes nothing of its own: the state is that of the nodes under it.
    pub reach: String,
}

/// One Advisory finding.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct VmodelFindingRow {
    /// `VMOD001`, `VMOD004`, `VMOD013` or `VMOD020`.
    pub rule: String,
    /// Always `advisory` here: the rule macro has no severity for these ids.
    pub severity: String,
    /// The severity the design table gives it at the check, land and release gates.
    pub gates: Vec<String>,
    /// The node.
    pub node: String,
    /// The message.
    pub message: String,
}

/// The serializable form of `r`.
// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT
// frob:ticket 01M9V1R1YK9W8534SXHHY74Q2S
// frob:ticket 01MA11WZHFXF06BCZYZ96J0W3N
// frob:ticket 01MB783XW4BFCTK0GFCN1678V2
pub fn data(r: &VReport) -> VmodelData {
    VmodelData {
        needs: r
            .needs
            .iter()
            .map(|n| VmodelNeed {
                need: n.need.clone(),
                reqs: n.reqs,
                specified: n.specified,
                designed: n.designed,
                built: n.built,
                bound: n.bound,
                verified: n.verified,
                by_state: n
                    .by_state
                    .iter()
                    .map(|(k, v)| ((*k).to_owned(), *v))
                    .collect(),
                via_children: n.via_children,
            })
            .collect(),
        nodes: r
            .nodes
            .iter()
            .map(|n| VmodelNode {
                id: n.id.clone(),
                origin: n.origin.to_owned(),
                level: n.level.clone(),
                owes: VmodelOwes {
                    level: n.owed.level.to_owned(),
                    test_level: n.owed.test_level.to_owned(),
                    reach: n.owed.reach.to_owned(),
                },
                kind: n.kind.as_str().to_owned(),
                status: n.status.as_str().to_owned(),
                parents: n.parents.clone(),
                children: n.children.clone(),
                evidence: n
                    .evidence
                    .iter()
                    .map(|e| VmodelItem {
                        item: e.item.clone(),
                        state: e.state.as_str().to_owned(),
                        runners: e.runners.clone(),
                    })
                    .collect(),
                own: n.own.map(|s| s.as_str().to_owned()),
                children_state: n.children_state.map(|s| s.as_str().to_owned()),
                state: n.state.as_str().to_owned(),
                via_children: n.via_children,
                file: n.file.clone(),
            })
            .collect(),
        findings: r
            .findings
            .iter()
            .map(|f| VmodelFindingRow {
                rule: f.rule.to_owned(),
                severity: "advisory".to_owned(),
                gates: grimble_bind::vmodel_status::gates(f.rule)
                    .map(str::to_owned)
                    .to_vec(),
                node: f.node.clone(),
                message: f.message.clone(),
            })
            .collect(),
        would_flip: r
            .flips
            .iter()
            .map(|f| VmodelFlip {
                node: f.node.clone(),
                from: f.from.as_str().to_owned(),
                to: f.to.as_str().to_owned(),
            })
            .collect(),
    }
}

/// Human lines: the coverage table, a state line per need, then the findings.
// frob:ticket 01M9TZGEY7ZJRXXGXZ6E5P92HT
pub fn render(v: &VmodelData) -> Vec<String> {
    let mut out = vec![format!(
        "{:<28} {:>5} {:>9} {:>8} {:>5} {:>6} {:>8}",
        "need", "reqs", "specified", "designed", "built", "bound", "verified"
    )];
    for n in &v.needs {
        out.push(format!(
            "{:<28} {:>5} {:>9} {:>8} {:>5} {:>6} {:>8}",
            n.need, n.reqs, n.specified, n.designed, n.built, n.bound, n.verified
        ));
        let count = |s: &str| n.by_state.get(s).copied().unwrap_or(0);
        out.push(format!(
            "  unbuilt: {}  missing: {}  planned: {}  stub: {}  stale: {}  via-children: {}",
            n.reqs.saturating_sub(n.built),
            count("missing"),
            count("planned"),
            count("stub"),
            count("stale"),
            n.via_children
        ));
    }
    out.push("bound means the evidence resolves and has never been recorded as run; verified needs a run record, and none exists yet".to_owned());
    for f in &v.findings {
        out.push(format!("advisory {}: {}", f.rule, f.message));
    }
    for f in &v.would_flip {
        out.push(format!(
            "would flip with narrow_via_children: {} {} -> {}",
            f.node, f.from, f.to
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble/src/vmodel_view.rs::render
    #[test]
    fn render_has_a_header_and_the_never_run_note_even_with_no_needs() {
        let v = VmodelData {
            needs: Vec::new(),
            nodes: Vec::new(),
            findings: Vec::new(),
            would_flip: Vec::new(),
        };
        let lines = render(&v);
        assert!(lines[0].starts_with("need"));
        assert!(
            lines
                .iter()
                .any(|l| l.contains("never been recorded as run"))
        );
    }
}
