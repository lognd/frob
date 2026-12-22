//! `grimble next`: the shared `next` verb (`gob_product::next_verb!`) listing only the adoption gaps whose
//! command is a grimble command (docs/design/shared/adoption.md section 6, slice AD2). It works with no config file.

// frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ

use std::path::{Path, PathBuf};

/// The repository root of `cwd`, as every grimble verb finds it.
fn locate(cwd: &Path) -> PathBuf {
    gob_product::workspace::locate_root("grimble", cwd)
}

/// No adoption ladder outside frob: nothing can regress.
// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
fn no_regressions(_root: &Path) -> Vec<String> {
    Vec::new()
}

/// Attach the plain text rows.
fn with_rows(
    payload: gob_cli::Payload<gob_product::next_cmd::NextData>,
    rows: Vec<String>,
    _root: &Path,
) -> gob_cli::Payload<gob_product::next_cmd::NextData> {
    payload.with_rendered(rows)
}

gob_product::next_verb!(
    "grimble",
    locate,
    &["grimble.toml", "frob.toml"],
    Some("grimble"),
    no_regressions,
    with_rows
);
