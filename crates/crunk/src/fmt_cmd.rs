//! `crunk fmt`: canonical formatting for the design's JSON files (docs/design/shared/verb-cohesion.md, V5).
//!
//! Every `*.json` under `design/` is rewritten as sorted-key, two-space JSON with one final
//! newline, keeping the file's line-ending style. `--check` reports instead of writing.

// frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ

use std::path::{Path, PathBuf};

use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use serde::Serialize;
use serde_json::Value;

use crate::PRODUCT;

/// Rewrite the design's JSON files in canonical form.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "fmt",
    product = "crunk",
    idempotent = true,
    exits(ok, negative, refused, usage, internal)
)]
pub struct Fmt {
    check: bool,
}

/// `Fmt` flags.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
struct FmtArgs {
    #[arg(
        long,
        help = "Report unformatted files and exit 1 instead of rewriting them"
    )]
    check: bool,
}

/// What `fmt` did.
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct FmtData {
    /// True for `--check`.
    pub check: bool,
    /// How many JSON files were examined.
    pub files: usize,
    /// Files that were (or, with `--check`, would be) rewritten.
    pub changed: Vec<String>,
    /// Files that are not valid JSON and were left alone.
    pub skipped: Vec<String>,
}

// frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
/// `value` with every object's keys in sorted order.
fn sorted(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

// frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
/// The canonical text of `bytes` (LF terminated, then CRLF when the file used CRLF), or why it is not JSON.
pub(crate) fn canonical(bytes: &[u8]) -> Result<String, String> {
    let value: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let mut text = serde_json::to_string_pretty(&sorted(value)).map_err(|e| e.to_string())?;
    text.push('\n');
    let crlf = bytes.windows(2).filter(|w| *w == b"\r\n").count();
    #[allow(clippy::naive_bytecount)]
    let lf = bytes.iter().filter(|&&b| b == b'\n').count() - crlf;
    Ok(if crlf > lf {
        text.replace('\n', "\r\n")
    } else {
        text
    })
}

// frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
/// Every `*.json` under `dir`, depth first, skipping dot directories and symlinks.
fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_symlink() || entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if kind.is_dir() {
            json_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "json") {
            out.push(path);
        }
    }
}

impl Command for Fmt {
    type Data = FmtData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<FmtArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<FmtArgs>(m)?;
        Ok(Self { check: a.check })
    }

    // frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
    fn run(&self, ctx: &Context) -> Outcome<FmtData> {
        let root = gob_product::workspace::locate_root(PRODUCT, &ctx.cwd);
        let mut paths = Vec::new();
        json_files(&root.join("design"), &mut paths);
        let mut data = FmtData {
            check: self.check,
            files: paths.len(),
            changed: Vec::new(),
            skipped: Vec::new(),
        };
        for path in &paths {
            let shown = path
                .strip_prefix(&root)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = std::fs::read(path)
                .map_err(|e| CliError::internal(format!("cannot read {shown}: {e}")))?;
            match canonical(&bytes) {
                Err(e) => {
                    tracing::warn!(path = %shown, error = %e, "fmt skipped a file that is not JSON");
                    data.skipped.push(shown);
                }
                Ok(text) if text.as_bytes() == bytes.as_slice() => {
                    tracing::debug!(path = %shown, "already formatted");
                }
                Ok(text) => {
                    if !self.check {
                        std::fs::write(path, text).map_err(|e| {
                            CliError::internal(format!("cannot write {shown}: {e}"))
                        })?;
                        tracing::info!(path = %shown, "file formatted");
                    }
                    data.changed.push(shown);
                }
            }
        }
        if self.check && !data.changed.is_empty() {
            let message = format!(
                "{} file(s) not formatted: {}",
                data.changed.len(),
                data.changed.join(", ")
            );
            let value = serde_json::to_value(&data).map_err(CliError::internal)?;
            return Err(CliError::Gate {
                message,
                data: value,
                warnings: Vec::new(),
            });
        }
        let mut payload = Payload::new(data.clone()).with_already(data.changed.is_empty());
        payload.warnings = data
            .skipped
            .iter()
            .map(|p| format!("{p}: not valid JSON, left alone"))
            .collect();
        Ok(payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
    // frob:tests crates/crunk/src/fmt_cmd.rs::canonical
    #[test]
    fn keys_sort_and_the_file_ends_in_one_newline() {
        let text = canonical(br#"{"b":1,"a":{"z":[1,2],"y":null}}"#).unwrap();
        assert_eq!(
            text,
            "{\n  \"a\": {\n    \"y\": null,\n    \"z\": [\n      1,\n      2\n    ]\n  },\n  \"b\": 1\n}\n"
        );
        assert_eq!(canonical(text.as_bytes()).unwrap(), text, "idempotent");
    }

    // frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
    // frob:tests crates/crunk/src/fmt_cmd.rs::canonical
    #[test]
    fn crlf_files_stay_crlf_and_garbage_is_refused() {
        let text = canonical(b"{\r\n\"a\":1\r\n}\r\n").unwrap();
        assert_eq!(text, "{\r\n  \"a\": 1\r\n}\r\n");
        assert!(canonical(b"not json").is_err());
    }
}
