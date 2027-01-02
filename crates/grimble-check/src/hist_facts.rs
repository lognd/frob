//! The facts HIST001 and HIST002 judge, read from the model and the git history (the decisions live in `grimble-arch`).
//!
//! Two separate steps keep the rules pure: [`ModelShape`] reads nodes, their `owns` ownership, declared flows and
//! negative claims out of the model (no git); [`cochange_facts`] then maps the merge-base-anchored history window
//! through that ownership into node transactions.

// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP

use std::collections::BTreeSet;
use std::path::Path;

use std::cell::RefCell;
use std::collections::HashMap;

use gob_git::{HistoryOpts, HistoryWindow, LogMemo, TxKey};
use gob_walk::Selector;
use gob_walk::selector::Tri;
use grimble_arch::{ClaimPair, CochangeFacts, HistTx, History};
use grimble_bind::owner::PathLeaves;
use grimble_model::ModelFiles;
use grimble_model::ast::{ClaimWhat, ClauseKind, EntityKind, Header};
use grimble_model::model::{Index, load_roots};

/// One node that owns files.
#[derive(Debug, Clone)]
struct Owner {
    /// The node's full name.
    name: String,
    /// The model file that declares it.
    file: String,
    /// The parsed `owns` selectors.
    owns: Vec<Selector>,
    /// How many walked files the node owns (the tighter owner wins a shared file).
    files: BTreeSet<usize>,
}

/// What the model says about nodes, ownership, flows and negative claims.
#[derive(Debug, Clone, Default)]
pub struct ModelShape {
    owners: Vec<Owner>,
    flows: BTreeSet<(String, String)>,
    claims: Vec<ClaimPair>,
}

/// The node an item path resolves to, as its full name.
fn node_name(
    idx: &Index<'_>,
    ctx: &[String],
    path: &grimble_model::ast::RefPath,
) -> Option<String> {
    let r = idx.resolve(ctx, path)?;
    (idx.kind(r.rec) == EntityKind::Node).then(|| idx.entities[r.rec].full.clone())
}

impl ModelShape {
    /// Read `model` and count which of the walked `paths` each node surely owns.
    // frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
    #[must_use]
    pub fn read(model: &ModelFiles, paths: &[&str]) -> Self {
        let mut shape = Self::default();
        for root in &load_roots(model) {
            let idx = Index::build(root);
            for rec in &idx.entities {
                let e = rec.entity;
                match e.kind {
                    EntityKind::Node => shape.add_owner(&idx, rec),
                    EntityKind::Flow => {
                        if let Header::Flow { from, to, .. } = &e.header
                            && let (Some(a), Some(b)) = (
                                node_name(&idx, &rec.ctx, from),
                                node_name(&idx, &rec.ctx, to),
                            )
                        {
                            shape.flows.insert((a, b));
                        }
                    }
                    EntityKind::Claim => shape.add_claims(&idx, rec),
                    _ => {}
                }
            }
        }
        for o in &mut shape.owners {
            o.files = paths
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    o.owns
                        .iter()
                        .any(|s| s.truth(&PathLeaves::new(p)) == Tri::Yes)
                })
                .map(|(i, _)| i)
                .collect();
        }
        shape.owners.retain(|o| !o.files.is_empty());
        shape
    }

    /// Record a node with its `owns` selectors.
    fn add_owner(&mut self, idx: &Index<'_>, rec: &grimble_model::model::EntityRec<'_>) {
        let owns: Vec<Selector> = rec
            .entity
            .clauses
            .iter()
            .filter_map(|c| match &c.kind {
                ClauseKind::Owns(sel) => sel.parsed.as_ref().ok().cloned(),
                _ => None,
            })
            .collect();
        if !owns.is_empty() && !rec.entity.extension {
            self.owners.push(Owner {
                name: rec.full.clone(),
                file: idx.path(rec.file).to_owned(),
                owns,
                files: BTreeSet::new(),
            });
        }
    }

    /// Record the `never A depends on B` and `never A flows to B` statements of a claim item.
    fn add_claims(&mut self, idx: &Index<'_>, rec: &grimble_model::model::EntityRec<'_>) {
        for c in &rec.entity.clauses {
            let ClauseKind::What(w) = &c.kind else {
                continue;
            };
            let (a, b, verb) = match w {
                ClaimWhat::Depends(a, b) => (a, b, "depends on"),
                ClaimWhat::Noflow(a, b) => (a, b, "flows to"),
                _ => continue,
            };
            if let (Some(from), Some(to)) =
                (node_name(idx, &rec.ctx, a), node_name(idx, &rec.ctx, b))
            {
                self.claims.push(ClaimPair {
                    claim: rec.full.clone(),
                    stated: format!("never {} {verb} {}", a.dotted(), b.dotted()),
                    from,
                    to,
                    file: idx.path(rec.file).to_owned(),
                });
            }
        }
    }

    /// The node that owns `path`: the owner of the fewest walked files when several cover it, then the first name.
    #[must_use]
    pub fn owner_of(&self, path: &str) -> Option<&str> {
        let leaves = PathLeaves::new(path);
        self.owners
            .iter()
            .filter(|o| o.owns.iter().any(|s| s.truth(&leaves) == Tri::Yes))
            .min_by(|a, b| (a.files.len(), &a.name).cmp(&(b.files.len(), &b.name)))
            .map(|o| o.name.as_str())
    }

    /// Ordered `(inner, outer)` pairs where every walked file of `inner` is also owned by `outer`.
    #[must_use]
    pub fn contained(&self) -> BTreeSet<(String, String)> {
        let mut out = BTreeSet::new();
        for inner in &self.owners {
            for outer in &self.owners {
                if inner.name != outer.name && inner.files.is_subset(&outer.files) {
                    out.insert((inner.name.clone(), outer.name.clone()));
                }
            }
        }
        out
    }

    /// The facts minus the history: nodes with their files, declared flows and claims between owning nodes.
    fn facts(
        &self,
        history: History,
        code_edges: BTreeSet<(String, String)>,
        bug_hotspot: bool,
    ) -> CochangeFacts {
        let mut edges = self.flows.clone();
        edges.extend(code_edges);
        CochangeFacts {
            history,
            nodes: self
                .owners
                .iter()
                .map(|o| (o.name.clone(), o.file.clone()))
                .collect(),
            edges,
            contained: self.contained(),
            claims: self.claims.clone(),
            bug_hotspot,
        }
    }

    /// Number of nodes that own at least one walked file.
    #[must_use]
    pub fn owning_nodes(&self) -> usize {
        self.owners.len()
    }
}

/// Cargo dependency edges between crate directories, lifted to the nodes that own their manifests.
fn code_edges(root: &Path, paths: &[&str], shape: &ModelShape) -> BTreeSet<(String, String)> {
    let mut deps = gob_symbols::CrateDeps::new(root);
    let dirs: BTreeSet<String> = paths.iter().filter_map(|p| deps.crate_of(p)).collect();
    let node_of = |dir: &str| {
        let manifest = if dir.is_empty() {
            "Cargo.toml".to_owned()
        } else {
            format!("{dir}/Cargo.toml")
        };
        shape.owner_of(&manifest).map(str::to_owned)
    };
    let mut out = BTreeSet::new();
    for (from, tos) in grimble_arch::manifest_edges(root, &mut deps, &dirs) {
        for to in tos {
            if let (Some(a), Some(b)) = (node_of(&from), node_of(&to))
                && a != b
            {
                out.insert((a, b));
            }
        }
    }
    out
}

/// The transaction key as text.
fn key_text(key: TxKey) -> String {
    match key {
        TxKey::Ticket(t) | TxKey::Commit(t) => t,
    }
}

/// The facts for HIST001 to HIST004 of the repository at `root`, or why its history cannot be read.
///
/// `bug_hotspot` turns HIST004 on (it is off by default). `opts` are the `[history]` knobs.
///
/// `None` is returned when fewer than two nodes own files (nothing to pair) and the history is never read.
///
/// # Errors
/// The message when `root` is not inside a git repository or git fails.
// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
// frob:ticket 01MBA4S6AFX96MCK0HAEXGXK3P
pub fn cochange_facts(
    root: &Path,
    paths: &[&str],
    model: &ModelFiles,
    base: Option<&str>,
    bug_hotspot: bool,
    opts: &HistoryOpts,
    memo: Option<LogMemo<'_>>,
) -> Result<Option<CochangeFacts>, String> {
    let shape = ModelShape::read(model, paths);
    if shape.owning_nodes() < 2 {
        return Ok(None);
    }
    let repo = gob_git::Repo::discover(root).map_err(|e| e.to_string())?;
    // A path recurs across thousands of commits, so its owner is resolved once.
    let owners: RefCell<HashMap<String, Option<String>>> = RefCell::new(HashMap::new());
    let unit = |p: &str| {
        if let Some(hit) = owners.borrow().get(p) {
            return hit.clone();
        }
        let owner = shape.owner_of(p).map(str::to_owned);
        owners.borrow_mut().insert(p.to_owned(), owner.clone());
        owner
    };
    // A base that does not resolve (a fresh clone without the branch) falls back to the checked-out head.
    let window = repo
        .history_window_memo(root, base, opts, &unit, memo)
        .or_else(|_| repo.history_window_memo(root, None, opts, &unit, memo))
        .map_err(|e| e.to_string())?;
    let history = match window {
        HistoryWindow::Resolved { transactions, .. } => History::Window(
            transactions
                .into_iter()
                .map(|t| HistTx {
                    key: key_text(t.key),
                    nodes: t.units,
                    fix: t.fix,
                    conventional: t.conventional,
                })
                .collect(),
        ),
        HistoryWindow::Unresolved { reason } => History::Unresolved(reason.to_owned()),
    };
    let edges = code_edges(root, paths, &shape);
    Ok(Some(shape.facts(history, edges, bug_hotspot)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str = "grimble = \"2\";\nmodule m;\n\
        node app { owns \"src/app/**\"; }\n\
        node billing { owns \"src/billing/**\"; }\n\
        node tests { owns \"src/**\"; }\n\
        claim apart { never app depends on billing; }\n";

    // frob:tests crates/grimble-check/src/hist_facts.rs::ModelShape
    #[test]
    fn nodes_own_files_and_claims_and_containment_are_read() {
        let files = ModelFiles::new()
            .with_file("m.grmb", MODEL)
            .with_root("m.grmb");
        let paths = ["src/app/a.rs", "src/billing/b.rs", "src/other.rs"];
        let shape = ModelShape::read(&files, &paths);
        assert_eq!(shape.owner_of("src/app/a.rs"), Some("app"));
        assert_eq!(shape.owner_of("src/billing/b.rs"), Some("billing"));
        assert_eq!(shape.owner_of("src/other.rs"), Some("tests"));
        assert!(
            shape
                .contained()
                .contains(&("app".to_owned(), "tests".to_owned()))
        );
        assert_eq!(shape.claims.len(), 1);
        assert_eq!(shape.claims[0].stated, "never app depends on billing");
    }

    // frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
    // frob:tests crates/grimble-check/src/hist_facts.rs::ModelShape.owning_nodes
    #[test]
    fn owning_nodes_counts_the_nodes_that_own_a_walked_file() {
        let files = ModelFiles::new()
            .with_file("m.grmb", MODEL)
            .with_root("m.grmb");
        let shape = ModelShape::read(&files, &["src/app/a.rs", "src/billing/b.rs"]);
        assert_eq!(shape.owning_nodes(), 3, "app, billing and the catch-all");
        let one = ModelShape::read(&files, &["src/app/a.rs"]);
        assert_eq!(one.owning_nodes(), 2);
    }

    // frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
    // frob:tests crates/grimble-check/src/hist_facts.rs::cochange_facts
    #[test]
    fn fewer_than_two_owning_nodes_never_read_history() {
        let files = ModelFiles::new()
            .with_file(
                "m.grmb",
                "grimble = \"2\";\nmodule m;\nnode solo { owns \"src/**\"; }\n",
            )
            .with_root("m.grmb");
        let dir = tempfile::tempdir().expect("tempdir");
        let got = cochange_facts(
            dir.path(),
            &["src/a.rs"],
            &files,
            None,
            false,
            &HistoryOpts::default(),
            None,
        );
        assert!(
            matches!(got, Ok(None)),
            "no pair to judge, so no git is consulted"
        );
    }
}
