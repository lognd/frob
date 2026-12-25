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
    // frob:ticket 01MAMTBVSQM1YMG06YVNHFBP7T
    rows.extend(regression_line(root));
    payload.with_pretty(rows)
}

// frob:ticket 01MAMTBVSQM1YMG06YVNHFBP7T
/// The `frob next` row naming closed bug tickets with no regression test, read from the newest `share_window` leased closes; `None` when there are none or the ledger cannot be read.
fn regression_line(root: &Path) -> Option<String> {
    let clock: std::sync::Arc<dyn gob_time::Clock> = std::sync::Arc::new(gob_time::SystemClock);
    let ws = frob_evidence::Workspace::open(root, clock).ok()?;
    let base = frob_worktree::work::base_branch(&ws.ledger);
    let window = frob_pm::PmConfig::load_repo_wide(root, &base)
        .ok()?
        .evidence
        .share_window;
    let closes = frob_evidence::shares::recent_closes(&ws.ledger, window).ok()?;
    regression_row(
        frob_evidence::shares::bugs_without_regression(&closes),
        window,
    )
}

// frob:ticket 01MAMTBVSQM1YMG06YVNHFBP7T
/// The row text for `n` bug closes lacking a regression test among the newest `window` leased closes; `None` when `n` is 0.
fn regression_row(n: usize, window: u32) -> Option<String> {
    (n > 0).then(|| {
        format!("{n} closed bug ticket(s) lack a regression test (newest {window} closes checked): run `frob test prove TICKET --test ID` or `frob ticket evidence add --regression-test`")
    })
}

#[cfg(test)]
mod tests {
    use super::regression_row;

    // frob:ticket 01MAMTBVSQM1YMG06YVNHFBP7T
    #[test]
    fn regression_row_appears_only_when_bugs_lack_a_test() {
        assert_eq!(regression_row(0, 50), None);
        let row = regression_row(2, 50).expect("row");
        assert!(row.starts_with("2 closed bug ticket(s) lack a regression test"));
        assert!(row.contains("newest 50 closes") && row.contains("frob test prove"));
    }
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
