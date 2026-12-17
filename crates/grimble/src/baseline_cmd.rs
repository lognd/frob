//! `baseline adopt|prune`: the grimble tables of the host baseline file.

// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3

use std::path::Path;

use gob_check::CheckReport;
use grimble_check::CheckOptions;

use crate::workspace::check_error;

/// One full unscoped run: a partial run would let `prune` drop keys the run never evaluated.
// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
fn full_run(_ctx: &gob_cli::Context, root: &Path) -> Result<CheckReport, gob_cli::CliError> {
    let options = CheckOptions {
        skip_telemetry: true,
        ..CheckOptions::default()
    };
    grimble_check::run(root, &options)
        .map(|run| run.report)
        .map_err(check_error)
}

gob_product::baseline_verbs!("grimble", full_run);
