//! The static Tailwind 3 reader: the `theme` / `theme.extend` region of a JS or TS config.
//!
//! The fallback when the project's own Tailwind cannot be run. The bounded, side-effect free
//! evaluator over the syntax tree lives in `gob-symbols` (which owns tree-sitter) and returns
//! plain data; this module supplies the capped relative-`.json` loader.

// frob:ticket 01M9YFQA9MGZV0RG0WNE2564PG

use std::path::Path;

pub use gob_symbols::{TailwindEntry as Entry, TailwindV3Read as V3Read, TailwindVal as Val};

/// Read the theme of config `source`. `config_path` (when given) resolves relative `.json`
/// imports; without it only same-file constants resolve.
pub fn read_v3(source: &str, config_path: Option<&Path>) -> V3Read {
    gob_symbols::read_tailwind_v3(source, config_path, &|p| super::read_config_capped(p).ok())
}
