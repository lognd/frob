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
pub(crate) fn model_bytes(path: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;
    let cap = gob_fs::MAX_CONFIG_BYTES;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(cap + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > cap {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("larger than the {cap}-byte read cap"),
        ));
    }
    Ok(bytes)
}
