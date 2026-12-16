//! `explain links`: the ports of a repository (docs/design/grimble/links.md 4.4, slice K0), read-only.
//!
//! Lists every `http` port with direction, key, provenance and outcome, then a count per outcome.
//! Nothing is derived into the model and no finding is raised.

// frob:ticket 01M9YGDPGA8PSRT2H602BH280H

use std::path::Path;

use gob_cli::CliError;
use gob_symbols::{SymbolGraph, extract_file};

use crate::workspace::check_error;

/// The rendered ports of the repository at `root`.
pub(crate) fn lines(root: &Path) -> Result<Vec<String>, CliError> {
    let entries = grimble_check::walk_repo(root).map_err(check_error)?;
    let symbols = entries
        .iter()
        .filter_map(|e| {
            let text = std::fs::read_to_string(root.join(&e.path)).ok()?;
            Some(extract_file(e, &text))
        })
        .collect();
    let graph = SymbolGraph::from_files(symbols);
    let analysis = gob_frameworks::analyze(root, &entries, &graph);
    let ports = gob_frameworks::http_ports(&analysis.calls, &analysis.routes);
    tracing::info!(ports = ports.len(), "links listed");
    Ok(gob_frameworks::render_ports(&ports))
}

#[cfg(test)]
mod tests {
    // frob:tests crates/grimble/src/links_cmd.rs::lines
    #[test]
    fn lists_matched_unmatched_and_unresolved_ports_with_counts() {
        let dir = tempfile::tempdir().expect("tmp");
        let root = dir.path();
        std::fs::create_dir_all(root.join("api")).expect("mkdir");
        std::fs::create_dir_all(root.join("web")).expect("mkdir");
        std::fs::write(
            root.join("api/orders.py"),
            "from fastapi import APIRouter\n\nrouter = APIRouter(prefix='/api')\n\n\n@router.post('/orders')\ndef create_order():\n    return {}\n",
        )
        .expect("py");
        std::fs::write(
            root.join("web/Orders.tsx"),
            "export const a = () => fetch('/api/orders', { method: 'POST' });\nexport const b = () => fetch('/api/gone');\nexport const c = () => fetch(base);\n",
        )
        .expect("tsx");
        let lines = super::lines(root).expect("lines");
        let text = lines.join("\n");
        assert!(
            text.contains("POST /api/orders  literal  matched"),
            "{text}"
        );
        assert!(
            text.contains("GET /api/gone  literal  unmatched (no-counterpart)"),
            "{text}"
        );
        assert!(text.contains("unresolved (path-opaque)"), "{text}");
        assert!(
            text.ends_with("matched: 2\nunmatched: 1\nunresolved: 1"),
            "{text}"
        );
        assert_eq!(lines, super::lines(root).expect("again"), "deterministic");
    }
}
