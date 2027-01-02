//! Judge the members of a `where` claim that an edit removed, against the model as it stands.
//!
//! A member the base had and the head lacks is a weakening (claim-compaction.md S5): until a reviewer approves
//! the removal, the member stays in force, so its `CLAIM001` verdict is computed here and not skipped. The
//! check pass cannot do it (it has no base model), so the binder, which holds the base and the approvals, passes
//! the removed members in. Unknown fails closed: an end that no longer resolves to a node is Unresolved.

// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F

use crate::ast::RefPath;
use crate::claim::{Graph, Verdict, flow_verdict};
use crate::model::{Index, ModelFiles, load_roots};
use crate::span::Span;

/// One member the base had: its anchor, the full names of its two nodes, and which graph it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemovedMember {
    /// `claim/C[X, Y]`.
    pub anchor: String,
    /// The full names of the two nodes.
    pub ends: (String, String),
    /// True for `never X depends on Y`, false for `never X flows to Y`.
    pub depends: bool,
}

fn path(full: &str) -> RefPath {
    RefPath {
        rooted: false,
        segments: full.split('.').map(str::to_owned).collect(),
        span: Span::default(),
    }
}

/// The verdict of each of `members` on the declared flows of `files`, in order. A decided verdict of any model root
/// wins; when none decides, the first Unresolved stands, and with no model at all every member is Unresolved.
// frob:ticket 01MB9N5JXSFWQY6R0W4C93J93F
#[must_use]
pub fn judge_removed(files: &ModelFiles, members: &[RemovedMember]) -> Vec<(String, Verdict)> {
    let roots = load_roots(files);
    let idxs: Vec<Index<'_>> = roots.iter().map(Index::build).collect();
    members
        .iter()
        .map(|m| {
            let graph = if m.depends {
                Graph::Dependency
            } else {
                Graph::Data
            };
            let mut verdict = Verdict::Unresolved(format!(
                "`{}`: the model has no root to judge the removed member in",
                m.anchor
            ));
            let mut first = true;
            for idx in &idxs {
                let v = flow_verdict(
                    idx,
                    &[],
                    (&path(&m.ends.0), &path(&m.ends.1)),
                    (false, graph),
                    idx.degraded,
                );
                let decided = !matches!(v, Verdict::Unresolved(_));
                if first || decided {
                    verdict = v;
                    first = false;
                }
                if decided {
                    break;
                }
            }
            (m.anchor.clone(), verdict)
        })
        .collect()
}
