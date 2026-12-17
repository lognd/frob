//! Authored pages that must carry an ack row: the tutorial topics (drift-lock-v2.md DL3).
//!
//! A topic file `docs/tutorial/<product>/<id>.md` is an authored artefact, so its digest is a
//! row in `frob.lock` that only `frob ack` writes; the generator never does (section 3.2).

// frob:ticket 01MA2H8GBAKVQSYSFSZ8A4MSHB

use std::path::Path;

use gob_cache::Cache;
use gob_lock::{LockEntry, LockFile};
use gob_symbols::{SymbolGraph, SymbolRecord, Symref, build_graph};
use gob_walk::{WalkConfig, walk};

use crate::error::AckError;
use crate::inputs::PRODUCT;

const TUTORIAL_DIR: &str = "docs/tutorial/";

/// The generated manifest whose presence says this repository keeps a pinned tutorial.
const MANIFEST: &str = "docs/tutorial/MANIFEST.toml";

/// True for `docs/tutorial/<product>/<id>.md`, a topic file.
pub fn is_topic_path(path: &str) -> bool {
    path.strip_prefix(TUTORIAL_DIR)
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(product, file)| {
            !product.is_empty()
                && !file.contains('/')
                && std::path::Path::new(file)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"))
                && file.len() > 3
        })
}

/// Where one topic file stands against its lock row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinState {
    /// The row matches the file.
    Live,
    /// The file has no row (a new topic, or never acked).
    Missing,
    /// The file changed since the row was recorded.
    Stale {
        /// Who recorded the row.
        acked_by: String,
        /// When (RFC 3339).
        acked_at: String,
    },
}

/// One topic file and its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pin {
    /// Repo-relative path, which is also the lock key.
    pub path: String,
    /// Live, missing or stale.
    pub state: PinState,
}

fn matches_row(rec: &SymbolRecord, e: &LockEntry) -> bool {
    let d = &rec.digests;
    d.sig.to_string() == e.sig
        && d.body.to_string() == e.body
        && d.doc.to_string() == e.doc
        && d.attr.to_string() == e.attr
        && d.contract.to_string() == e.contract
}

/// The state of every topic file in `graph` against `lock`, sorted by path; empty when the
/// repository has no `docs/tutorial/MANIFEST.toml`.
pub fn pins(graph: &SymbolGraph, lock: &LockFile) -> Vec<Pin> {
    if graph.get(&Symref::file(MANIFEST)).is_none() {
        return Vec::new();
    }
    let mut out: Vec<Pin> = graph
        .records()
        .filter(|r| r.symref == Symref::file(r.symref.path()) && is_topic_path(r.symref.path()))
        .map(|rec| {
            let path = rec.symref.path().to_owned();
            let state = match lock.entries.get(&path) {
                None => PinState::Missing,
                Some(e) if matches_row(rec, e) => PinState::Live,
                Some(e) => PinState::Stale {
                    acked_by: e.acked_by.clone(),
                    acked_at: e.acked_at.clone(),
                },
            };
            Pin { path, state }
        })
        .collect();
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// [`pins`] for the repository at `root`, built from the tutorial files alone (no whole-repo graph).
///
/// # Errors
/// The walk or `frob.lock` fails.
pub fn collect_pins(root: &Path) -> Result<Vec<Pin>, AckError> {
    let config = WalkConfig {
        exclude: vec!["/.frob/".to_owned(), "/target/".to_owned()],
        ..WalkConfig::default()
    };
    let mut walked = walk(root, &config)?;
    walked.files.retain(|f| f.path.starts_with(TUTORIAL_DIR));
    let cache = Cache::open_shared(root, ".frob");
    let graph = build_graph(root, &walked.files, &cache);
    let lock = LockFile::load(&root.join(gob_lock::file_name(PRODUCT)))?;
    Ok(pins(&graph, &lock))
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob-ack/src/pins.rs::is_topic_path
    #[test]
    fn topic_paths_are_product_then_id() {
        assert!(is_topic_path("docs/tutorial/frob/first.md"));
        assert!(!is_topic_path("docs/tutorial/MANIFEST.toml"));
        assert!(!is_topic_path("docs/tutorial/frob/sub/x.md"));
        assert!(!is_topic_path("docs/tutorial/planned-words.txt"));
        assert!(!is_topic_path("docs/other/frob/first.md"));
    }
}
