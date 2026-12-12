//! grimble's view of the shared workspace helpers: `gob-product` with the product name bound.

use std::path::{Path, PathBuf};

use gob_check::CheckError;
use gob_cli::CliError;
use gob_config::{ConfigError, TableDescription};

use crate::PRODUCT;

/// The nearest ancestor of `cwd` holding `grimble.toml` or a `.git` entry, else `cwd`.
pub(crate) fn locate_root(cwd: &Path) -> PathBuf {
    gob_product::workspace::locate_root(PRODUCT, cwd)
}

/// A config failure as a refusal naming the file to fix.
pub(crate) fn config_refusal(e: &ConfigError) -> CliError {
    gob_product::workspace::config_refusal(PRODUCT, e)
}

/// Map a pipeline failure onto the exit table (docs/design/shared/cli-contract.md section 2).
pub(crate) fn check_error(err: CheckError) -> CliError {
    gob_product::workspace::check_error(PRODUCT, err)
}

/// Every registered config table sorted by name (inventory order is link-dependent).
pub(crate) fn registered_tables() -> Vec<TableDescription> {
    gob_product::workspace::registered_tables()
}

/// The text of repository file `rel` under `root`, read within the shared size cap and refusing a
/// linked path component; `None` when it is absent, unreadable, oversized or not text (logged).
pub(crate) fn repo_text(root: &Path, rel: &str) -> Option<String> {
    match gob_fs::read_repo_file_capped(root, rel, gob_fs::MAX_CONFIG_BYTES) {
        Ok(text) => text,
        Err(e) => {
            tracing::warn!(rel, error = %e, "repository file not read");
            None
        }
    }
}

/// The bytes of the model file at `path`, refusing one longer than the shared size cap (a model
/// file is data its author shapes, so a huge or endless one must not fill memory).
// frob:ticket 01M9NBVN0RCRTJ023458R0Q72V
pub(crate) fn model_bytes(path: &Path) -> std::io::Result<Vec<u8>> {
    gob_fs::read_regular_capped_bytes(path, gob_fs::MAX_CONFIG_BYTES)?
        .ok_or_else(|| std::io::ErrorKind::NotFound.into())
}

#[cfg(test)]
mod tests {
    use super::model_bytes;

    // frob:tests crates/grimble/src/workspace.rs::model_bytes
    // frob:ticket 01M9NBVN0RCRTJ023458R0Q72V
    #[test]
    fn model_bytes_reads_a_file_and_refuses_a_missing_or_oversized_one() {
        let dir = tempfile::tempdir().expect("tempdir");
        let ok = dir.path().join("a.grimble");
        std::fs::write(&ok, b"abc").expect("write");
        assert_eq!(model_bytes(&ok).expect("read"), b"abc");
        let missing = model_bytes(&dir.path().join("none")).expect_err("missing");
        assert_eq!(missing.kind(), std::io::ErrorKind::NotFound);
        let big = dir.path().join("big");
        std::fs::File::create(&big)
            .and_then(|f| f.set_len(gob_fs::MAX_CONFIG_BYTES + 1))
            .expect("sparse file");
        let over = model_bytes(&big).expect_err("oversized");
        assert_eq!(over.kind(), std::io::ErrorKind::InvalidInput);
    }
}
