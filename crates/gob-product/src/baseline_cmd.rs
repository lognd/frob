//! `baseline adopt|prune` for grimble and crunk: write and shrink the host baseline file's own tables.
//!
//! The logic is shared here; each product invokes [`baseline_verbs!`](crate::baseline_verbs) once
//! because the verb derive needs a literal `product = "..."`. Only the invoking product's tables
//! (`[grimble.*]`, `[crunk.*]`) are written; every other tool's tables are kept as read
//! (config-consolidation.md 4.3). frob keeps its own verbs because its ticket is resolved against
//! the ledger; a product without a ledger takes the handle as written and BASE002, which frob runs,
//! judges whether it is live.

// frob:ticket 01MA27TGQY908Q8T0XX4RM54J3

use std::path::Path;

use gob_check::CheckReport;
use gob_cli::CliError;
use gob_rules::{Baseline, BaselineError, RuleId, baseline_file_name};
use schemars::JsonSchema;
use serde::Serialize;

/// The most a baseline file is read.
const MAX_BASELINE_BYTES: u64 = 8 * 1024 * 1024;

/// Output of `baseline adopt`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BaselineAdoptData {
    /// The rule that was adopted.
    pub rule: String,
    /// Findings recorded as baseline keys.
    pub keys: usize,
    /// The ticket that owns paying the debt down.
    pub ticket: String,
    /// The baseline file written, relative to the repository root.
    pub path: String,
}

/// Output of `baseline prune`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BaselinePruneData {
    /// Keys removed because their finding no longer occurs, as `RULE key`.
    pub removed: Vec<String>,
    /// Rules whose table emptied and was deleted.
    pub tables_deleted: Vec<String>,
    /// Whether the file was rewritten (false when it was already minimal or absent).
    pub written: bool,
    /// The baseline file, relative to the repository root.
    pub path: String,
}

/// One row of `baseline list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BaselineListRow {
    /// The rule whose table holds the key.
    pub rule: String,
    /// The ticket that owns paying the table down.
    pub ticket: String,
    /// The fingerprint, 64 hex digits.
    pub key: String,
    /// Which finding it is (the finding's message when the row was written or last pruned); empty for a legacy row.
    pub subject: String,
}

/// Output of `baseline list`.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct BaselineListData {
    /// The baseline file read, relative to the repository root.
    pub path: String,
    /// Every baselined key, by rule then key.
    pub rows: Vec<BaselineListRow>,
    /// Rows that carry no subject text; `baseline prune` writes it.
    pub unlabelled: usize,
}

/// The rows of the baseline text `existing` (all of `tool`'s and every other tool's tables), optionally of one `rule`.
///
/// # Errors
/// [`BaselineError`] when the text is not a valid baseline.
// frob:ticket 01MB9BMQGT6TEDTRJCRVA073VG
pub fn list_text(
    existing: Option<&str>,
    rule: Option<&str>,
    path: &str,
) -> Result<BaselineListData, BaselineError> {
    let baseline = match existing {
        Some(text) => Baseline::parse(text)?,
        None => Baseline::default(),
    };
    let rows: Vec<BaselineListRow> = baseline
        .rows(rule)
        .into_iter()
        .map(|r| BaselineListRow {
            rule: r.rule,
            ticket: r.ticket,
            key: r.key,
            subject: r.subject,
        })
        .collect();
    let unlabelled = rows.iter().filter(|r| r.subject.is_empty()).count();
    Ok(BaselineListData {
        path: path.to_owned(),
        rows,
        unlabelled,
    })
}

/// One printed line per row, then a hint when some rows carry no text.
// frob:ticket 01MB9BMQGT6TEDTRJCRVA073VG
#[must_use]
pub fn list_lines(data: &BaselineListData) -> Vec<String> {
    let mut lines: Vec<String> = data
        .rows
        .iter()
        .map(|r| {
            let subject = if r.subject.is_empty() {
                "(no text; `baseline prune` writes it)"
            } else {
                r.subject.as_str()
            };
            format!(
                "{} {} {} {}",
                r.rule,
                r.ticket,
                &r.key[..12.min(r.key.len())],
                subject
            )
        })
        .collect();
    if lines.is_empty() {
        lines.push(format!("{} holds no baselined keys", data.path));
    } else if data.unlabelled > 0 {
        lines.push(format!(
            "{} of {} row(s) have no text; run `baseline prune` once to write it",
            data.unlabelled,
            data.rows.len()
        ));
    }
    lines
}

/// A ticket handle as the ledger writes it: `~` and at least four letters or digits.
fn is_handle(ticket: &str) -> bool {
    ticket
        .strip_prefix('~')
        .is_some_and(|rest| rest.len() >= 4 && rest.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// The baseline text at `root`, `None` when the file is absent; a link or an oversized file is refused.
// frob:ticket 01MA35WAHX30X2RM40BBS3QPYB
fn read_text(root: &Path, name: &str) -> Result<Option<String>, CliError> {
    let path = root.join(name);
    if gob_fs::entry_metadata(&path)
        .ok()
        .flatten()
        .is_some_and(|m| m.file_type().is_symlink())
    {
        return Err(CliError::Usage(format!(
            "{name} is a symbolic link; refusing to follow it"
        )));
    }
    gob_fs::read_regular_capped(&path, MAX_BASELINE_BYTES).map_err(CliError::internal)
}

/// Add `rule`'s table to the baseline text `existing` under `tool`; returns the new text and key count.
///
/// # Errors
/// [`BaselineError`] when the existing text is unreadable or the adoption is refused.
pub fn adopt_text(
    existing: Option<&str>,
    tool: &str,
    rule: &RuleId,
    reason: &str,
    ticket: &str,
    report: &CheckReport,
) -> Result<(String, usize), BaselineError> {
    let mut baseline = match existing {
        Some(text) => Baseline::parse(text)?,
        None => Baseline::default(),
    };
    let findings: Vec<_> = report.findings.clone();
    let keys = baseline.adopt(tool, rule, reason, ticket, &findings)?;
    Ok((baseline.render(), keys))
}

/// Adopt the standing Error findings of `rule` from `report` into `tool`'s table of the baseline at `root`.
///
/// # Errors
/// A usage error for a malformed rule id or handle or a refused adoption; an internal one for IO.
pub fn adopt(
    root: &Path,
    tool: &str,
    rule: &str,
    reason: &str,
    ticket: &str,
    report: &CheckReport,
) -> Result<BaselineAdoptData, CliError> {
    let rule_id: RuleId = rule
        .parse()
        .map_err(|e| CliError::Usage(format!("`{rule}` is not a rule id: {e}")))?;
    if !is_handle(ticket) {
        return Err(CliError::Usage(format!(
            "`{ticket}` is not a ticket handle (a `~` and the handle letters); open one with `frob ticket new`"
        )));
    }
    let name = baseline_file_name(root);
    let existing = read_text(root, &name)?;
    let (text, keys) = adopt_text(existing.as_deref(), tool, &rule_id, reason, ticket, report)
        .map_err(|e| CliError::Usage(e.to_string()))?;
    gob_fs::write_atomic(&root.join(&name), text.as_bytes()).map_err(CliError::internal)?;
    tracing::info!(tool, rule, keys, ticket, "baseline adopt written");
    Ok(BaselineAdoptData {
        rule: rule_id.to_string(),
        keys,
        ticket: ticket.to_owned(),
        path: name,
    })
}

/// The rows of the baseline file `name` at `root`, optionally of one `rule`.
///
/// # Errors
/// A usage error for an unreadable baseline or a rule that is not an id; an internal one for IO.
// frob:ticket 01MB9BMQGT6TEDTRJCRVA073VG
pub fn list(root: &Path, name: &str, rule: Option<&str>) -> Result<BaselineListData, CliError> {
    if let Some(r) = rule {
        r.parse::<RuleId>()
            .map_err(|e| CliError::Usage(format!("`{r}` is not a rule id: {e}")))?;
    }
    let existing = read_text(root, name)?;
    list_text(existing.as_deref(), rule, name).map_err(|e| CliError::Usage(e.to_string()))
}

/// Prune `tool`'s tables of the baseline at `root` against one full unscoped `report`.
///
/// # Errors
/// A usage error for an unreadable baseline; an internal one for IO.
pub fn prune(root: &Path, tool: &str, report: &CheckReport) -> Result<BaselinePruneData, CliError> {
    let name = baseline_file_name(root);
    let untouched = |written| BaselinePruneData {
        removed: Vec::new(),
        tables_deleted: Vec::new(),
        written,
        path: name.clone(),
    };
    let Some(existing) = read_text(root, &name)? else {
        tracing::info!(tool, "baseline prune: no baseline file");
        return Ok(untouched(false));
    };
    let input = gob_check::baseline_input::prune_input(report);
    let pruned = gob_rules::pruned_text(tool, &existing, None, &input)
        .map_err(|e| CliError::Usage(e.to_string()))?;
    let Some((text, done)) = pruned else {
        return Ok(untouched(false));
    };
    gob_fs::write_atomic(&root.join(&name), text.as_bytes()).map_err(CliError::internal)?;
    tracing::info!(
        tool,
        removed = done.removed.len(),
        tables_deleted = done.tables_deleted.len(),
        "baseline prune written"
    );
    Ok(BaselinePruneData {
        removed: done
            .removed
            .iter()
            .map(|(rule, key)| format!("{rule} {key}"))
            .collect(),
        tables_deleted: done.tables_deleted,
        written: true,
        path: name,
    })
}

/// Define the `baseline adopt` and `baseline prune` verbs for one product.
///
/// `$product` is the product name literal, which is also the tool whose tables the verbs write;
/// `$full_run` is `fn(&Context, &Path) -> Result<CheckReport, CliError>`, one full unscoped run.
#[macro_export]
macro_rules! baseline_verbs {
    ($product:literal, $full_run:path) => {
        use gob_cli::clap::{ArgMatches, Command as ClapCommand};
        use gob_cli::{CliError, Command, Context, Outcome, Payload};

        /// The flags of `baseline adopt`.
        #[derive(Debug, Clone, clap::Args)]
        #[command(about = None, long_about = None)]
        struct AdoptArgs {
            #[arg(required = true, value_name = "RULE", help = "Rule id to adopt")]
            rule: String,
            #[arg(long, required = true, help = "Why this debt is accepted")]
            reason: String,
            #[arg(long, required = true, help = "Ticket handle that owns paying it down")]
            ticket: String,
        }

        /// The flags of `baseline list`.
        #[derive(Debug, Clone, clap::Args)]
        #[command(about = None, long_about = None)]
        struct ListArgs {
            #[arg(value_name = "RULE", help = "Only this rule's rows")]
            rule: Option<String>,
        }

        /// The flags of `baseline prune`: none beyond the global ones.
        #[derive(Debug, Clone, clap::Args)]
        #[command(about = None, long_about = None)]
        struct PruneArgs {}

        /// Record the standing Error findings of `RULE` as baselined debt, under a reason and an owning ticket.
        #[derive(Debug, Clone, Default, gob_cli::Command)]
        #[command(verb = "baseline adopt", next = "check", topic = "menu", example = "baseline adopt <rule> --reason \"<why>\" --ticket <ticket>", product = $product, exits(ok, refused, usage, internal))]
        pub struct BaselineAdopt {
            rule: String,
            reason: String,
            ticket: String,
        }

        /// Remove baseline keys whose finding no longer occurs, judged by one full unscoped check.
        #[derive(Debug, Clone, Default, gob_cli::Command)]
        #[rustfmt::skip]
        #[command(verb = "baseline prune", next = "check", topic = "menu", example = "baseline prune", product = $product, idempotent = true, exits(ok, refused, usage, internal))]
        pub struct BaselinePrune;

        /// Print every baselined key with the text that says which finding it is, optionally of one rule.
        #[derive(Debug, Clone, Default, gob_cli::Command)]
        #[rustfmt::skip]
        #[command(verb = "baseline list", next = "baseline prune", topic = "menu", example = "baseline list <rule>", product = $product, idempotent = true, exits(ok, usage, internal))]
        pub struct BaselineList {
            rule: Option<String>,
        }

        impl Command for BaselineList {
            type Data = $crate::baseline_cmd::BaselineListData;

            fn configure(cmd: ClapCommand) -> ClapCommand {
                gob_cli::augment::<ListArgs>(cmd)
            }

            fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
                let a = gob_cli::parse::<ListArgs>(m)?;
                Ok(Self { rule: a.rule })
            }

            fn run(&self, ctx: &Context) -> Outcome<Self::Data> {
                let root = $crate::workspace::locate_root($product, &ctx.cwd);
                let name = gob_rules::baseline_file_name(&root);
                let data = $crate::baseline_cmd::list(&root, &name, self.rule.as_deref())?;
                let rows = $crate::baseline_cmd::list_lines(&data);
                Ok(Payload::new(data).with_rendered(rows))
            }
        }

        impl Command for BaselineAdopt {
            type Data = $crate::baseline_cmd::BaselineAdoptData;

            fn configure(cmd: ClapCommand) -> ClapCommand {
                gob_cli::augment::<AdoptArgs>(cmd)
            }

            fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
                let a = gob_cli::parse::<AdoptArgs>(m)?;
                Ok(Self {
                    rule: a.rule,
                    reason: a.reason,
                    ticket: a.ticket,
                })
            }

            fn run(&self, ctx: &Context) -> Outcome<Self::Data> {
                let root = $crate::workspace::locate_root($product, &ctx.cwd);
                let report = $full_run(ctx, &root)?;
                let data = $crate::baseline_cmd::adopt(
                    &root,
                    $product,
                    &self.rule,
                    &self.reason,
                    &self.ticket,
                    &report,
                )?;
                let rows = vec![format!(
                    "adopted {} {} finding(s) into {} under {}",
                    data.keys, data.rule, data.path, data.ticket
                )];
                Ok(Payload::new(data).with_rendered(rows))
            }
        }

        impl Command for BaselinePrune {
            type Data = $crate::baseline_cmd::BaselinePruneData;

            fn configure(cmd: ClapCommand) -> ClapCommand {
                gob_cli::augment::<PruneArgs>(cmd)
            }

            fn from_matches(m: &ArgMatches) -> Result<Self, CliError> {
                gob_cli::parse::<PruneArgs>(m)?;
                Ok(Self)
            }

            fn run(&self, ctx: &Context) -> Outcome<Self::Data> {
                let root = $crate::workspace::locate_root($product, &ctx.cwd);
                let name = gob_rules::baseline_file_name(&root);
                if !root.join(&name).exists() {
                    let data = $crate::baseline_cmd::BaselinePruneData {
                        removed: Vec::new(),
                        tables_deleted: Vec::new(),
                        written: false,
                        path: name.clone(),
                    };
                    return Ok(Payload::new(data)
                        .with_rendered(vec![format!("no {name}; nothing to prune")]));
                }
                let report = $full_run(ctx, &root)?;
                let data = $crate::baseline_cmd::prune(&root, $product, &report)?;
                let row = if data.written {
                    format!(
                        "pruned {} key(s) and {} table(s) from {}",
                        data.removed.len(),
                        data.tables_deleted.len(),
                        data.path
                    )
                } else {
                    format!("{} is already minimal", data.path)
                };
                Ok(Payload::new(data).with_rendered(vec![row]))
            }
        }

        /// Register the `baseline` verbs.
        pub fn register(cli: gob_cli::Cli) -> gob_cli::Cli {
            cli.register::<BaselineAdopt>()
                .register::<BaselinePrune>()
                .register::<BaselineList>()
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_A: &str = "0e22defaf42bb08d35b059ac06b98df7369cfa8b7d7ea03e76ffa4a434d7478d";
    const KEY_B: &str = "0fcbc946afee66a8533c44c33241fcc6c96db40f275065d7f88bca8e95823624";

    fn text() -> String {
        format!(
            "version = 2\n\n[grimble.DUP005]\nreason = \"r\"\nticket = \"~ABCD\"\nfindings = [\n  \"{KEY_A}  `a::f` has the same shapes as `b::g`\",\n  \"{KEY_B}\",\n]\n"
        )
    }

    // frob:tests crates/gob-product/src/baseline_cmd.rs::list_text
    #[test]
    fn list_shows_text_for_labelled_rows_and_counts_legacy_ones() {
        let data = list_text(Some(&text()), None, "frob-baseline.toml").unwrap();
        assert_eq!(data.rows.len(), 2);
        assert_eq!(data.unlabelled, 1);
        let lines = list_lines(&data);
        assert!(lines[0].contains("`a::f`"), "{lines:?}");
        assert!(lines[1].contains("no text"), "{lines:?}");
        assert!(lines[2].contains("1 of 2"), "{lines:?}");
    }

    // frob:tests crates/gob-product/src/baseline_cmd.rs::list_text
    #[test]
    fn list_filters_by_rule_and_reads_a_missing_file_as_empty() {
        assert!(
            list_text(Some(&text()), Some("DOC001"), "b")
                .unwrap()
                .rows
                .is_empty()
        );
        let none = list_text(None, None, "frob-baseline.toml").unwrap();
        assert!(list_lines(&none)[0].contains("no baselined keys"));
    }
}
