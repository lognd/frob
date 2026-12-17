//! `baseline adopt|prune`: the crunk tables of the host baseline file.

// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3

use std::path::Path;

use gob_check::CheckReport;

/// One full unscoped run: a partial run would let `prune` drop keys the run never evaluated.
// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3
fn full_run(_ctx: &gob_cli::Context, root: &Path) -> Result<CheckReport, gob_cli::CliError> {
    crunk_check::run(root, &crunk_check::CheckOptions::default())
        .map(|run| run.report)
        .map_err(|e| gob_cli::CliError::Usage(e.to_string()))
}

gob_product::baseline_verbs!("crunk", full_run);
