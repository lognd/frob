//! The library behind the `rule test`, `rule check`, `rule word list` and `rule fmt` verbs
//! (docs/design/shared/grl-spec.md section 11): every product registers thin commands over these functions.
//!
//! Each function takes rule text and returns plain serializable data plus the lines the text view
//! prints, so the products only read files, map the data to an envelope and pick the exit code.

// frob:ticket 01M3ZX7FCFBJSWMTZGCQMW7215

pub mod catalog;
pub mod check;
pub mod fix;
pub mod fmt;
// frob:ticket 01M3ZX7HCQYMTNB9S8ANCZA04W
pub mod new;
pub mod test;
// frob:ticket 01M3ZX7H8FPEAY1X1WVW1PNXXN
pub mod why;

use std::path::Path;

use gob_text::SourceText;

/// Directories rule discovery never descends into (on top of `gob-walk`'s `target` and `node_modules`).
const SKIPPED_DIRS: [&str; 2] = [".git", ".jj"];

/// Every `.grl` file under `dir`, as `/`-separated paths relative to `root`, sorted.
///
/// # Errors
/// An I/O error when `dir` is not a readable directory.
// frob:ticket 01M9XB28QWBZEXR1SVD6JVATKB
pub fn discover_rules(root: &Path, dir: &Path) -> std::io::Result<Vec<String>> {
    if !std::fs::metadata(dir)?.is_dir() {
        return Err(std::io::Error::other("not a directory"));
    }
    let found = gob_walk::walk_paths(dir, &gob_walk::WalkConfig::source_scan(&SKIPPED_DIRS))
        .map_err(std::io::Error::other)?;
    let mut out: Vec<String> = found
        .files
        .iter()
        .filter(|f| Path::new(&f.path).extension().is_some_and(|e| e == "grl"))
        .map(|f| {
            let abs = dir.join(&f.path);
            gob_path::forward_slashes(abs.strip_prefix(root).unwrap_or(&abs))
        })
        .collect();
    out.sort();
    Ok(out)
}

// frob:ticket 01M973MDV943D07Y7NKH81A7VV
/// One compiler diagnostic, located.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, schemars::JsonSchema)]
pub struct Diag {
    /// The code such as `GRL001`; empty for a syntax error.
    pub code: String,
    /// `error` or `warning`.
    pub severity: String,
    /// 1-based line of the primary label (0 when it cannot be located).
    pub line: u32,
    /// 1-based byte column of the primary label (0 when it cannot be located).
    pub col: u32,
    /// The message.
    pub message: String,
    /// The `= help:` lines of the diagnostic, such as `did you mean `call`?`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub help: Vec<String>,
}

// frob:ticket 01M973MDV943D07Y7NKH81A7VV
/// Parse and check one rule file: the located diagnostics, and whether any is an error.
pub fn diagnostics(path: &str, source: &str) -> (Vec<Diag>, bool) {
    diagnostics_with(path, source, None)
}

// frob:ticket 01MA2PVHT3TA0S6SRYQ1Q38789
/// [`diagnostics`] with the `config.*` relations typed from `schema` (`None` leaves them unchecked).
pub fn diagnostics_with(
    path: &str,
    source: &str,
    schema: Option<&crate::catalog::ConfigSchema>,
) -> (Vec<Diag>, bool) {
    let found = crate::check::compile_diagnostics_with(path, source, schema);
    let text = SourceText::new(source.to_owned()).ok();
    let mut has_error = false;
    let diags = found
        .iter()
        .map(|d| {
            let error = d.severity == crate::check::Severity::Error;
            has_error |= error;
            let lc = text
                .as_ref()
                .and_then(|t| t.line_col(d.primary.span.range.start()));
            Diag {
                code: d.code.map(|c| c.as_str().to_owned()).unwrap_or_default(),
                severity: if error { "error" } else { "warning" }.to_owned(),
                line: lc.map_or(0, |l| l.line),
                col: lc.map_or(0, |l| l.col),
                message: d.message.clone(),
                help: d.helps.clone(),
            }
        })
        .collect();
    (diags, has_error)
}

/// The rule file parsed, or `None` when it has syntax errors (the checker reports those).
pub(crate) fn parse_clean(path: &str, source: &str) -> Option<crate::grl::ast::File> {
    let parsed = crate::grl::parse(gob_text::FileInterner::new().intern(path), source);
    parsed.is_ok().then_some(parsed.file)
}
