//! `frob next`: the shared `next` verb (`gob_product::next_verb!`), listing every adoption gap
//! (docs/design/shared/adoption.md section 6, slice AD2). The steps, order and rows are in
//! `gob_product::next_cmd`; this file only says where frob's repository root is.

// frob:ticket 01MA4NC2JQM8VVHQP6GCCCWJAJ

use std::path::{Path, PathBuf};

use crate::pretty::PrettyExt;

/// Attach the rows with the TTY decoration frob gives every text view.
fn with_pretty_rows(
    payload: gob_cli::Payload<gob_product::next_cmd::NextData>,
    rows: Vec<String>,
) -> gob_cli::Payload<gob_product::next_cmd::NextData> {
    payload.with_pretty(rows)
}

/// The repository containing `cwd`, as frob finds it.
fn locate(cwd: &Path) -> PathBuf {
    crate::workspace::Located::discover(cwd).root
}

gob_product::next_verb!("frob", locate, &["frob.toml"], None, with_pretty_rows);
