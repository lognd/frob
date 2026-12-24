//! `frob next`: the shared `next` verb (`gob_product::next_verb!`), listing every adoption gap
//! (docs/design/shared/adoption.md section 6, slice AD2). The steps, order and rows are in
//! `gob_product::next_cmd`; this file only says where frob's repository root is.

// frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ

use std::path::{Path, PathBuf};

use crate::pretty::PrettyExt;

/// Attach the rows with the TTY decoration frob gives every text view.
// frob:ticket 01MADRJ4P8JT1P0Y4TCX9PQVK6
// frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
fn with_pretty_rows(
    payload: gob_cli::Payload<gob_product::next_cmd::NextData>,
    mut rows: Vec<String>,
    root: &Path,
) -> gob_cli::Payload<gob_product::next_cmd::NextData> {
    if let Some(hint) = frob_check::ladder::next_level_hint(root) {
        rows.push(hint);
    }
    // frob:ticket 01MAMTBPBH9BR9BS8E8VJ24QYR
    rows.extend(crate::ticket::backfill_cmd::backlog_line(root));
    payload.with_pretty(rows)
}

/// The repository containing `cwd`, as frob finds it.
fn locate(cwd: &Path) -> PathBuf {
    crate::workspace::Located::discover(cwd).root
}

/// The `LADDER001` problems of the repository at `root`, as `next` lists them.
// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
fn regressions(root: &Path) -> Vec<String> {
    frob_check::ladder::regressions(root, None)
}

gob_product::next_verb!(
    "frob",
    locate,
    &["frob.toml"],
    None,
    regressions,
    with_pretty_rows
);
