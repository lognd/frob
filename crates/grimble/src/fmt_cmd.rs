//! `fmt [--check]`: the `grimble-model` formatter over every `.grmb` file.

use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use grimble_model::{format_file, parse_file};
use schemars::JsonSchema;
use serde::Serialize;

use crate::workspace::{check_error, locate_root};

/// Rewrite every `.grmb` file in alpha-normal form; `--check` only reports and exits 1 on a difference.
#[derive(Debug, Clone, Copy, Default, gob_cli::Command)]
#[command(
    verb = "fmt",
    next = "check",
    topic = "first",
    example = "fmt --check",
    product = "grimble",
    idempotent = true,
    exits(ok, negative, refused, usage, internal)
)]
pub struct Fmt {
    check: bool,
}

/// A file fmt would not rewrite.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Skipped {
    /// Repo-relative path.
    pub path: String,
    /// Why (a hole, an opaque or refused file).
    pub reason: String,
}

/// Output of `fmt`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FmtData {
    /// True under `--check` (nothing was written).
    pub check: bool,
    /// Files examined.
    pub files: usize,
    /// Files whose text differs from the formatted text (rewritten unless `--check`).
    pub changed: Vec<String>,
    /// Files fmt refused to touch.
    pub skipped: Vec<Skipped>,
    /// Advisory notes (mixed line endings that were normalized).
    pub notes: Vec<String>,
}

/// A file's line-ending style: formatting keeps it (the formatter itself works in LF).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Eol {
    /// The dominant terminator is CRLF.
    crlf: bool,
    /// Both CRLF and bare LF occur.
    mixed: bool,
}

impl Eol {
    // frob:ticket 01M963DEXFYQX4GFHRQSK0P9FS
    /// Detects the dominant terminator of `bytes` (ties go to LF).
    fn of(bytes: &[u8]) -> Self {
        let crlf = bytes.windows(2).filter(|w| *w == b"\r\n").count();
        let lf = bytes.split(|&b| b == b'\n').count() - 1 - crlf;
        Self {
            crlf: crlf > lf,
            mixed: crlf > 0 && lf > 0,
        }
    }

    // frob:ticket 01M963DEXFYQX4GFHRQSK0P9FS
    /// `text` (LF terminated) rewritten with this file's terminator.
    fn apply(self, text: &str) -> String {
        if self.crlf {
            text.replace("\r\n", "\n").replace('\n', "\r\n")
        } else {
            text.to_owned()
        }
    }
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

impl Command for Fmt {
    type Data = FmtData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        gob_cli::augment::<FmtArgs>(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        let a = gob_cli::parse::<FmtArgs>(m)?;
        Ok(Self { check: a.check })
    }

    // frob:ticket 01M963DEXFYQX4GFHRQSK0P9FS
    fn run(&self, ctx: &Context) -> Outcome<FmtData> {
        let root = locate_root(&ctx.cwd);
        let paths = grimble_check::survey(&root).map_err(check_error)?.models;
        let mut data = FmtData {
            check: self.check,
            files: paths.len(),
            changed: Vec::new(),
            skipped: Vec::new(),
            notes: Vec::new(),
        };
        for path in &paths {
            let full = root.join(path);
            let bytes = crate::workspace::model_bytes(&full)
                .map_err(|e| CliError::internal(format!("cannot read {path}: {e}")))?;
            let parsed = parse_file(path, &bytes);
            let eol = Eol::of(&bytes);
            match format_file(&parsed).map(|t| eol.apply(&t)) {
                Err(e) => {
                    tracing::warn!(%path, error = %e, "fmt skipped a damaged file");
                    data.skipped.push(Skipped {
                        path: path.clone(),
                        reason: e.to_string(),
                    });
                }
                Ok(text) if text.as_bytes() == bytes.as_slice() => {
                    tracing::debug!(%path, "already formatted");
                }
                Ok(text) => {
                    data.changed.push(path.clone());
                    if eol.mixed {
                        data.notes.push(format!(
                            "{path}: mixed line endings, normalized to {}",
                            if eol.crlf { "CRLF" } else { "LF" }
                        ));
                    }
                    if !self.check {
                        std::fs::write(&full, text)
                            .map_err(|e| CliError::internal(format!("cannot write {path}: {e}")))?;
                        tracing::info!(%path, "file formatted");
                    }
                }
            }
        }
        if self.check && (!data.changed.is_empty() || !data.skipped.is_empty()) {
            let message = format!(
                "{} file(s) not formatted, {} file(s) not checkable: {}",
                data.changed.len(),
                data.skipped.len(),
                data.changed
                    .iter()
                    .cloned()
                    .chain(data.skipped.iter().map(|s| s.path.clone()))
                    .collect::<Vec<_>>()
                    .join(", ")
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
            .map(|s| format!("{}: {}", s.path, s.reason))
            .chain(data.notes.iter().cloned())
            .collect();
        Ok(payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eol(crlf: bool, mixed: bool) -> Eol {
        Eol { crlf, mixed }
    }

    // frob:ticket 01M963DEXFYQX4GFHRQSK0P9FS
    // frob:tests crates/grimble/src/fmt_cmd.rs::Eol.of
    #[test]
    fn eol_is_detected_per_file() {
        assert_eq!(Eol::of(b"a\nb\n"), eol(false, false));
        assert_eq!(Eol::of(b"a\r\nb\r\n"), eol(true, false));
        assert_eq!(Eol::of(b"a\r\nb\r\nc\n"), eol(true, true));
        assert_eq!(Eol::of(b"a\nb\nc\r\n"), eol(false, true));
    }

    // frob:ticket 01M963DEXFYQX4GFHRQSK0P9FS
    // frob:tests crates/grimble/src/fmt_cmd.rs::Eol.apply
    #[test]
    fn formatted_text_keeps_the_files_terminator() {
        let crlf = Eol::of(b"x\r\ny\r\n");
        assert_eq!(crlf.apply("a\nb\n"), "a\r\nb\r\n");
        assert_eq!(crlf.apply("a\r\nb\n"), "a\r\nb\r\n");
        assert_eq!(Eol::of(b"x\n").apply("a\nb\n"), "a\nb\n");
    }
}
