//! `frob fmt`: canonical whitespace for `frob.toml` and `frob-baseline.toml` (docs/design/shared/verb-cohesion.md, V5).
//!
//! The rewrite is text-level so comments and ordering survive: trailing blanks are trimmed,
//! leading and trailing blank lines collapse to one final newline, and the file keeps its line
//! endings. `--check` reports instead of writing. Ledger text is not touched: the ledger is
//! append-only history and `frob ticket doctor` owns its repair.

// frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ

use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, Context, Outcome, Payload};
use schemars::JsonSchema;
use serde::Serialize;

use crate::workspace::Located;

/// The files `fmt` owns, relative to the repository root.
const FILES: [&str; 2] = ["frob.toml", "frob-baseline.toml"];

/// Rewrite `frob.toml` and `frob-baseline.toml` in canonical whitespace.
#[derive(Debug, Clone, Default, gob_cli::Command)]
#[command(
    verb = "fmt",
    next = "check",
    topic = "first",
    example = "fmt --check",
    product = "frob",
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
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct FmtData {
    /// True for `--check`.
    pub check: bool,
    /// How many of the files exist.
    pub files: usize,
    /// Files that were (or, with `--check`, would be) rewritten.
    pub changed: Vec<String>,
}

// frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
/// `text` with trailing blanks trimmed, outer blank lines dropped and one final newline, in its own line endings.
pub(crate) fn canonical(text: &str) -> String {
    let crlf = text.matches("\r\n").count();
    let lf = text.matches('\n').count() - crlf;
    let eol = if crlf > lf { "\r\n" } else { "\n" };
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    let start = lines.iter().position(|l| !l.is_empty());
    let Some(start) = start else {
        return String::new();
    };
    let end = lines.iter().rposition(|l| !l.is_empty()).unwrap_or(start);
    let mut out = lines[start..=end].join(eol);
    out.push_str(eol);
    out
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
    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    fn run(&self, ctx: &Context) -> Outcome<FmtData> {
        let (_repo, root) = Located::discover(&ctx.cwd).into_repo()?;
        let mut data = FmtData {
            check: self.check,
            files: 0,
            changed: Vec::new(),
        };
        for name in FILES {
            let path = root.join(name);
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            data.files += 1;
            let Some(formatted) = reformatted(name, bytes) else {
                continue;
            };
            if !self.check {
                std::fs::write(&path, &formatted)
                    .map_err(|e| CliError::internal(format!("cannot write {name}: {e}")))?;
                tracing::info!(name, "file formatted");
            }
            data.changed.push(name.to_owned());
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
        Ok(Payload::new(data.clone()).with_already(data.changed.is_empty()))
    }
}

/// The canonical text of file `name` when it differs from `bytes`; `None` for a file that is not UTF-8 or is already formatted.
// frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
fn reformatted(name: &str, bytes: Vec<u8>) -> Option<String> {
    let Ok(text) = String::from_utf8(bytes) else {
        tracing::warn!(name, "fmt skipped a file that is not UTF-8");
        return None;
    };
    let formatted = canonical(&text);
    if formatted == text {
        tracing::debug!(name, "already formatted");
        return None;
    }
    Some(formatted)
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MA2PVMK91FM637R8GGMSNXNZ
    // frob:tests crates/frob/src/fmt_cmd.rs::canonical
    #[test]
    fn whitespace_is_canonical_and_the_rewrite_is_idempotent() {
        let once = canonical("\n\n[a]  \nx = 1\t\n\n\n");
        assert_eq!(once, "[a]\nx = 1\n");
        assert_eq!(canonical(&once), once);
        assert_eq!(canonical("[a]\r\nx = 1  \r\n"), "[a]\r\nx = 1\r\n");
        assert_eq!(canonical("   \n"), "");
    }
}

#[cfg(test)]
mod split_helper_tests {
    use super::*;

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/fmt_cmd.rs::reformatted
    #[test]
    fn an_unformatted_file_yields_its_canonical_text() {
        assert_eq!(
            reformatted("a", b"x  \n\n\n".to_vec()),
            Some("x\n".to_owned())
        );
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/fmt_cmd.rs::reformatted
    #[test]
    fn an_already_formatted_file_yields_nothing() {
        assert_eq!(reformatted("a", b"x\n".to_vec()), None);
    }

    // frob:ticket 01MB8GXFAT4CR1MKKWTZ2ABJC5
    // frob:tests crates/frob/src/fmt_cmd.rs::reformatted
    #[test]
    fn a_file_that_is_not_utf8_yields_nothing() {
        assert_eq!(reformatted("a", vec![0xff, 0xfe]), None);
    }
}
