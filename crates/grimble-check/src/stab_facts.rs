//! The facts node-level STAB001 judges: the dependency edges the model declares between nodes.

// frob:ticket 01MBA149M5VES8X4V9A67005VJ

use grimble_arch::NodeStabFacts;
use grimble_model::ModelFiles;
use grimble_model::ast::{EntityKind, Header, RefPath};
use grimble_model::model::{Index, load_roots};

/// The node an item path resolves to, as its full name.
fn node_name(idx: &Index<'_>, ctx: &[String], path: &RefPath) -> Option<String> {
    let r = idx.resolve(ctx, path)?;
    (idx.kind(r.rec) == EntityKind::Node).then(|| idx.entities[r.rec].full.clone())
}

/// Every declared flow makes its subject node depend on its object node (the model's dependency graph).
///
/// A node declared in several files is anchored at the first one read.
// frob:ticket 01MBA149M5VES8X4V9A67005VJ
#[must_use]
pub fn stab_facts(model: &ModelFiles) -> NodeStabFacts {
    let mut facts = NodeStabFacts::default();
    for root in &load_roots(model) {
        let idx = Index::build(root);
        for rec in &idx.entities {
            match &rec.entity.header {
                Header::Flow { from, to, .. } => {
                    if let (Some(a), Some(b)) = (
                        node_name(&idx, &rec.ctx, from),
                        node_name(&idx, &rec.ctx, to),
                    ) && a != b
                    {
                        facts.edges.entry(a).or_default().insert(b);
                    }
                }
                _ if rec.entity.kind == EntityKind::Node => {
                    facts
                        .files
                        .entry(rec.full.clone())
                        .or_insert_with(|| idx.path(rec.file).to_owned());
                }
                _ => {}
            }
        }
    }
    facts
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MBA149M5VES8X4V9A67005VJ
    #[test]
    fn flows_become_dependency_edges_and_nodes_get_files() {
        // frob:tests crates/grimble-check/src/stab_facts.rs::stab_facts
        let src = "grimble = \"2\";\nmodule m;\n\nnode app : trusted { owns \"app/**\"; }\nnode core : trusted { owns \"core/**\"; }\nflow f : app calls core { sends Public; }\n";
        let files = ModelFiles::new().with_file("design/m.grmb", src.as_bytes().to_vec());
        let facts = stab_facts(&files);
        assert!(facts.edges["app"].contains("core"), "{facts:?}");
        assert_eq!(facts.files["app"], "design/m.grmb");
    }
}
