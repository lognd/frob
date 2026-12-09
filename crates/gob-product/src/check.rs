//! The generic `check` verb: flags in, [`Product::check`] out, the sibling document as data.

use std::marker::PhantomData;

use gob_check::{CheckError, FailOn};
use gob_cli::clap::ArgMatches;
use gob_cli::{CliError, Command, CommandMeta, Context, Described, ExitCode, Outcome, Payload};
use serde_json::{Value, json};

// frob:ticket 01M4K8TMXWK93ZKAAFQE9W4M0D
use crate::workspace::{check_error, require_untracked_state};
use crate::{CheckOptions, Product, ProductRun};

/// Run the rules over the repository and print the `gob.sibling/1` document; exit 1 when the gate fails.
#[derive(Debug, Clone)]
pub struct Check<P: Product> {
    only: Vec<String>,
    fail_on: Option<FailOn>,
    base: Option<String>,
    ticket_scope: Option<Vec<String>>,
    matches: ArgMatches,
    product: PhantomData<fn() -> P>,
}

impl<P: Product> Described for Check<P> {
    const META: CommandMeta = CommandMeta {
        verb: "check",
        product: P::NAME,
        idempotent: false,
        dry_run: false,
        exits: &[
            ExitCode::Ok,
            ExitCode::Negative,
            ExitCode::Usage,
            ExitCode::Refused,
            ExitCode::Internal,
        ],
        summary: P::CHECK_SUMMARY,
        module: module_path!(),
        deprecated: None,
        markdown: false,
        read_only: true,
    };
}

/// The string field `k` of a finding row, empty when absent.
fn text_of(f: &Value, k: &str) -> String {
    f[k].as_str().unwrap_or_default().to_owned()
}

/// `file:line:col: ` for a finding row, as much of it as the row has.
fn place_of(f: &Value) -> String {
    match (f["file"].as_str(), f["line"].as_u64(), f["column"].as_u64()) {
        (Some(file), Some(l), Some(c)) => format!("{file}:{l}:{c}: "),
        (Some(file), _, _) => format!("{file}: "),
        _ => String::new(),
    }
}

// frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
/// One text-view row: a place, a severity, the rules that said it and their shared message.
struct Row {
    place: String,
    severity: String,
    rules: Vec<String>,
    message: String,
}

// frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
impl Row {
    /// The row of one finding.
    fn of(f: &Value) -> Self {
        Self {
            place: place_of(f),
            severity: text_of(f, "severity"),
            rules: vec![text_of(f, "rule")],
            message: text_of(f, "message"),
        }
    }

    /// Whether `other` is the same unresolved statement at the same place, so it folds into this row.
    fn absorbs(&self, other: &Self) -> bool {
        self.severity == "unresolved"
            && other.severity == self.severity
            && self.place == other.place
            && self.message == other.message
    }

    /// The row as one line: `file:line:col: severity RULE[, RULE...] message`.
    fn line(&self) -> String {
        format!(
            "{}{} {} {}",
            self.place,
            self.severity,
            self.rules.join(", "),
            self.message
        )
    }
}

// frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
/// One line per finding: `file:line:col: severity RULE message`. Unresolved findings that give
/// the same reason at the same place (every rule that needed a scene that does not solve) share
/// one line naming each rule; the JSON document and the counts still carry one finding apiece.
fn lines_of(doc: &Value) -> Vec<String> {
    let mut rows: Vec<Row> = Vec::new();
    for f in doc["findings"].as_array().into_iter().flatten() {
        let row = Row::of(f);
        match rows.iter_mut().find(|r| r.absorbs(&row)) {
            Some(into) => into.rules.extend(row.rules),
            None => rows.push(row),
        }
    }
    rows.iter().map(Row::line).collect()
}

/// The data of a text-mode run: counts and finding lines instead of the whole document.
fn summary(run: &ProductRun, doc: &Value) -> Value {
    let c = gob_check::Counts::of(&run.report.findings);
    json!({
        "counts": {"error": c.error, "unresolved": c.unresolved},
        "suppressed": run.report.suppressed.len(),
        "lines": lines_of(doc),
    })
}

/// The check flags every product shares: `--only`, `--fail-on`, `--base`, `--ticket-scope`.
#[derive(Debug, Clone, Default, gob_cli::clap::Args)]
#[command(about = None, long_about = None)]
pub struct SharedFlags {
    /// Keep only these rule families or ids (comma separated)
    #[arg(long, value_name = "FAMILY", value_delimiter = ',')]
    only: Vec<String>,
    /// Exit 1 at or above this severity: error or none (default: [check] `fail_on`)
    #[arg(long = "fail-on", value_name = "SEVERITY")]
    fail_on: Option<String>,
    /// Ref diff-scoped rules diff against (echoed; no rule diffs yet)
    #[arg(long, value_name = "REF")]
    base: Option<String>,
    /// Repo-relative paths per-file rules are narrowed to (echoed; no per-file rule yet)
    #[arg(long = "ticket-scope", value_name = "PATH", value_delimiter = ',')]
    ticket_scope: Option<Vec<String>>,
}

/// Declare the shared check flags on `cmd`.
///
/// The default of [`Product::configure_check`]; a product with its own flag set replaces it.
#[must_use]
pub fn shared_flags(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
    gob_cli::augment::<SharedFlags>(cmd)
}

/// Parse a `--fail-on` spelling; an unknown or retired one is a usage error, never a silent default.
// frob:ticket 01M96B8MCR33BTYRQ58KNRRN93
fn parse_fail_on(text: Option<&str>) -> Result<Option<FailOn>, CliError> {
    text.map(FailOn::parse_config)
        .transpose()
        .map_err(|e| CliError::Usage(format!("--fail-on: {e}")))
}

impl<P: Product> Command for Check<P> {
    type Data = P::CheckData;

    fn configure(cmd: gob_cli::clap::Command) -> gob_cli::clap::Command {
        P::configure_check(cmd)
    }

    fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
        // A product with its own flag set (frob) does not declare every shared flag; clap
        // panics on an undeclared id, so such a product parses to the defaults.
        let declared = ["only", "fail_on", "base", "ticket_scope"]
            .iter()
            .all(|id| m.try_contains_id(id).is_ok());
        let flags: SharedFlags = if declared {
            gob_cli::parse(m)?
        } else {
            tracing::debug!("shared check flags not declared; using defaults");
            SharedFlags::default()
        };
        Ok(Self {
            only: flags.only,
            fail_on: parse_fail_on(flags.fail_on.as_deref())?,
            base: flags.base,
            ticket_scope: flags.ticket_scope,
            matches: m.clone(),
            product: PhantomData,
        })
    }

    fn run(&self, ctx: &Context) -> Outcome<P::CheckData> {
        let root = P::locate_root(&ctx.cwd);
        require_untracked_state(&root)?;
        let opts = CheckOptions {
            only: self.only.clone(),
            fail_on: self.fail_on,
            base: self.base.clone(),
            ticket_scope: self.ticket_scope.clone(),
        };
        tracing::debug!(product = P::NAME, root = ?root, "check started");
        P::check(ctx, &root, &opts, &self.matches)
    }
}

/// The sibling-document `check` of a product whose pipeline yields a [`ProductRun`].
///
/// Maps a pipeline failure to the exit table, returns the whole document in JSON mode and a
/// counts-plus-lines summary in text mode, and fails the gate (exit 1) when the report says so.
///
/// # Errors
///
/// The mapped [`CheckError`], or [`CliError::Gate`] when the report fails the gate.
pub fn sibling_check(
    product: &str,
    ctx: &Context,
    run: Result<ProductRun, CheckError>,
) -> Outcome<Value> {
    let run = run.map_err(|e| check_error(product, e))?;
    let doc = run.document.clone();
    let data = if ctx.json {
        doc.clone()
    } else {
        summary(&run, &doc)
    };
    if run.report.exit_code() == ExitCode::Negative {
        let c = gob_check::Counts::of(&run.report.findings);
        // frob:ticket 01M96D340GVHZPT9MFQ89MSV0S
        if !ctx.json {
            // The text view's report is the findings: stdout, with the one-line verdict on stderr.
            return Err(CliError::Findings(Box::new(gob_cli::FindingsFailure {
                summary: format!(
                    "{} error(s), {} unresolved ({} required)",
                    c.error,
                    c.unresolved,
                    run.report.required_unresolved()
                ),
                detail: lines_of(&doc).join(
                    "
",
                ),
                detail_on_stdout: true,
                data: data.clone(),
                findings: Vec::new(),
                warnings: run.warnings,
            })));
        }
        return Err(CliError::Gate {
            message: format!(
                "{} error(s), {} unresolved ({} required):\n{}",
                c.error,
                c.unresolved,
                run.report.required_unresolved(),
                lines_of(&doc).join("\n")
            ),
            data,
            warnings: run.warnings,
        });
    }
    let mut payload = Payload::new(data);
    payload.warnings = run.warnings;
    Ok(payload)
}

#[cfg(test)]
mod fail_on_tests {
    use super::*;

    // frob:ticket 01M96B8MCR33BTYRQ58KNRRN93
    // frob:tests crates/gob-product/src/check.rs::parse_fail_on
    #[test]
    fn unknown_spellings_are_usage_errors() {
        assert_eq!(parse_fail_on(None).expect("absent"), None);
        assert_eq!(
            parse_fail_on(Some("none")).expect("none"),
            Some(FailOn::None)
        );
        assert_eq!(
            parse_fail_on(Some("error")).expect("error"),
            Some(FailOn::Error)
        );
        for bad in ["warn", "advisory", "bogus"] {
            assert!(
                matches!(parse_fail_on(Some(bad)), Err(CliError::Usage(_))),
                "{bad}"
            );
        }
    }
}

#[cfg(test)]
mod lines_tests {
    use super::*;

    fn row(rule: &str, severity: &str, line: u64, message: &str) -> Value {
        json!({"rule": rule, "severity": severity, "file": "a.html", "line": line, "column": 1, "message": message})
    }

    // frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
    // frob:tests crates/gob-product/src/check.rs::lines_of
    #[test]
    fn unresolved_findings_with_one_reason_at_one_place_share_a_line() {
        let doc = json!({"findings": [
            row("LAYOUT001", "unresolved", 1, "scene does not solve"),
            row("LAYOUT002", "unresolved", 1, "scene does not solve"),
            row("SCENE002", "error", 1, "no data-id"),
            row("SLOP020", "unresolved", 1, "scene does not solve"),
        ]});
        assert_eq!(
            lines_of(&doc),
            [
                "a.html:1:1: unresolved LAYOUT001, LAYOUT002, SLOP020 scene does not solve",
                "a.html:1:1: error SCENE002 no data-id",
            ]
        );
    }

    // frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
    // frob:tests crates/gob-product/src/check.rs::lines_of
    #[test]
    fn findings_at_other_places_or_with_other_reasons_stay_apart() {
        let doc = json!({"findings": [
            row("A001", "error", 1, "same"),
            row("A002", "error", 1, "same"),
            row("U001", "unresolved", 1, "why one"),
            row("U002", "unresolved", 2, "why one"),
            row("U003", "unresolved", 1, "why two"),
        ]});
        assert_eq!(lines_of(&doc).len(), 5);
    }
}
