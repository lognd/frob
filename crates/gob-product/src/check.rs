//! The generic `check` verb: flags in, [`Product::check`] out, the sibling document as data.

use std::collections::{BTreeSet, HashMap};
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
        // frob:ticket 01MA5Z0HMC2881BR9NFE7GBG4D
        // frob:ticket 01MA5Z0YRDJNAP2G1JB2SMRCV7
        // A passing gate leads on to `next`; a failing one is followed through its error, so
        // the help trail is not a check/explain loop that never reaches `next` (DS8).
        crumbs: gob_cli::Crumbs {
            next: Some("next"),
            topic: Some("first"),
            example: Some("check --base main"),
        },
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

// frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
/// The `(rule, language)` of an unresolved "RULE has no LANG detector, so PATH cannot be judged" or "PATH has no X roles, so RULE cannot be decided" row.
///
/// Such a row says a rule does not read a language the repository has; it is noise per rule, so the
/// text view folds all of them into [`no_detector_line`].
fn no_detector_of(f: &Value) -> Option<(String, String)> {
    if f["severity"].as_str() != Some("unresolved") {
        return None;
    }
    let message = f["message"].as_str()?;
    let (subject, rest) = message.split_once(" has no ")?;
    if let Some((language, tail)) = rest.split_once(" detector, so ") {
        return tail
            .ends_with(" cannot be judged")
            .then(|| (subject.to_owned(), language.to_owned()));
    }
    // "FILE has no X roles, so RULE cannot be decided": the language is the file's extension.
    let (_, tail) = rest.split_once(" roles, so ")?;
    let rule = tail.strip_suffix(" cannot be decided")?;
    let extension = subject.rsplit_once('.').map_or(subject, |(_, e)| e);
    Some((rule.to_owned(), extension.to_owned()))
}

// frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
/// The one line that stands for every no-detector row: how many, which languages, where the detail is.
fn no_detector_line(product: &str, pairs: &BTreeSet<(String, String)>) -> String {
    let languages: BTreeSet<&str> = pairs.iter().map(|(_, l)| l.as_str()).collect();
    format!(
        "unresolved: {} rule/language pair(s) have no detector for {}; those files are not judged by those rules (`{product} check --json` lists each)",
        pairs.len(),
        languages.into_iter().collect::<Vec<_>>().join(", ")
    )
}

// frob:ticket 01M9BV36GMBWQJSC2TJS3YT0AZ
// frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
// frob:ticket 01M9P8GN16P2G6Q3TXZ1BDAD9S
// frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
/// One line per finding: `file:line:col: severity RULE message`. Unresolved findings that give
/// the same reason at the same place (every rule that needed a scene that does not solve) share
/// one line naming each rule, and every "has no LANG detector" row folds into one summary line at
/// the end, and the members of one `where` claim fold into one block per root edge or reason
/// (`claim_fold`); the JSON document and the counts still carry one finding apiece.
fn lines_of(product: &str, doc: &Value) -> Vec<String> {
    let mut rows: Vec<Row> = Vec::new();
    let mut undetected: BTreeSet<(String, String)> = BTreeSet::new();
    let mut folded: HashMap<(String, String), usize> = HashMap::new();
    let findings = doc["findings"].as_array().map_or(&[][..], Vec::as_slice);
    let (groups, absorbed) = crate::claim_fold::fold(findings);
    let mut blocks = crate::claim_fold::by_first(groups);
    for (i, f) in findings.iter().enumerate() {
        if absorbed.contains(&i) {
            // A member of a folded claim block: the block prints at its first member.
            if let Some(g) = blocks.remove(&i) {
                rows.push(Row {
                    place: g.place,
                    severity: g.severity,
                    rules: vec![g.rule],
                    message: g.text,
                });
            }
            continue;
        }
        if let Some(pair) = no_detector_of(f) {
            undetected.insert(pair);
            continue;
        }
        let row = Row::of(f);
        // Only an unresolved row can absorb another, so those are found by (place, message) in
        // one lookup rather than a scan of every earlier row (quadratic in the finding count).
        if row.severity != "unresolved" {
            rows.push(row);
            continue;
        }
        let key = (row.place.clone(), row.message.clone());
        if let Some(&at) = folded.get(&key) {
            rows[at].rules.extend(row.rules);
        } else {
            folded.insert(key, rows.len());
            rows.push(row);
        }
    }
    let mut lines: Vec<String> = rows.iter().map(Row::line).collect();
    if !undetected.is_empty() {
        lines.push(no_detector_line(product, &undetected));
    }
    lines
}

// frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
/// The sorted ids of the rules with a required Unresolved finding, the reason a run with no error still fails.
fn required_rules(report: &gob_check::CheckReport) -> Vec<String> {
    let ids: BTreeSet<String> = report
        .findings
        .iter()
        .filter(|f| f.severity == gob_rules::Severity::Unresolved && f.required.is_some())
        .map(|f| f.rule.as_str().to_owned())
        .collect();
    ids.into_iter().collect()
}

// frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
/// The one-line gate verdict. A run with no error that still fails says why (the required rules) and
/// names the command that explains the first, instead of reading as "0 error(s)".
fn verdict(product: &str, c: gob_check::Counts, required: usize, rules: &[String]) -> String {
    let Some(first) = rules.first().filter(|_| c.error == 0) else {
        return format!(
            "{} error(s), {} unresolved ({required} required)",
            c.error, c.unresolved
        );
    };
    format!(
        "no errors, but the gate fails on {required} required unresolved finding(s) of {}; resolve each, or run `{product} explain {first}` for what it needs ({} unresolved in all)",
        rules.join(", "),
        c.unresolved
    )
}

// frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
// frob:ticket 01M9P8GN16P2G6Q3TXZ1BDAD9S
/// The data of a text-mode run: counts and finding lines instead of the whole document.
fn summary(run: &ProductRun, lines: &[String]) -> Value {
    let c = gob_check::Counts::of(&run.report.findings);
    json!({
        "counts": {"error": c.error, "unresolved": c.unresolved},
        "suppressed": run.report.suppressed.len(),
        "lines": lines,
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
// frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
// frob:ticket 01M9P8GN16P2G6Q3TXZ1BDAD9S
pub fn sibling_check(
    product: &str,
    ctx: &Context,
    run: Result<ProductRun, CheckError>,
) -> Outcome<Value> {
    let run = run.map_err(|e| check_error(product, e))?;
    let doc = run.document.clone();
    // The text view's lines, built once for both the summary data and the gate detail.
    let lines = if ctx.json {
        Vec::new()
    } else {
        lines_of(product, &doc)
    };
    let data = if ctx.json {
        doc.clone()
    } else {
        summary(&run, &lines)
    };
    if run.report.exit_code() == ExitCode::Negative {
        let c = gob_check::Counts::of(&run.report.findings);
        // frob:ticket 01M96D340GVHZPT9MFQ89MSV0S
        if !ctx.json {
            // The text view's report is the findings: stdout, with the one-line verdict on stderr.
            return Err(CliError::Findings(Box::new(gob_cli::FindingsFailure {
                summary: verdict(
                    product,
                    c,
                    run.report.required_unresolved(),
                    &required_rules(&run.report),
                ),
                detail: lines.join("\n"),
                detail_on_stdout: true,
                data: data.clone(),
                findings: Vec::new(),
                warnings: run.warnings,
                next_command: None,
            })));
        }
        return Err(CliError::Gate {
            message: format!(
                "{}:\n{}",
                verdict(
                    product,
                    c,
                    run.report.required_unresolved(),
                    &required_rules(&run.report)
                ),
                lines_of(product, &doc).join("\n")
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

    fn many_rows() -> Vec<String> {
        let mut findings = Vec::new();
        for line in 1..=3000u64 {
            findings.push(row("TW001", "unresolved", line, "no tailwind"));
            findings.push(row("TW004", "unresolved", line, "no tailwind"));
        }
        findings.push(row("SCENE002", "error", 1, "no data-id"));
        lines_of("crunk", &json!({"findings": findings}))
    }

    // frob:ticket 01M9P8GN16P2G6Q3TXZ1BDAD9S
    // frob:tests crates/gob-product/src/check.rs::lines_of
    #[test]
    fn many_unresolved_rows_fold_by_place() {
        let lines = many_rows();
        assert_eq!(lines.len(), 3001);
        assert_eq!(lines[0], "a.html:1:1: unresolved TW001, TW004 no tailwind");
    }

    // frob:ticket 01M9P8GN16P2G6Q3TXZ1BDAD9S
    // frob:tests crates/gob-product/src/check.rs::lines_of
    #[test]
    fn many_unresolved_rows_keep_their_order() {
        let lines = many_rows();
        assert_eq!(
            lines[2999],
            "a.html:3000:1: unresolved TW001, TW004 no tailwind"
        );
        assert_eq!(lines[3000], "a.html:1:1: error SCENE002 no data-id");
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
            lines_of("grimble", &doc),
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
        assert_eq!(lines_of("grimble", &doc).len(), 5);
    }
}

#[cfg(test)]
mod no_detector_tests {
    use super::*;

    fn row(rule: &str, severity: &str, file: &str, message: &str) -> Value {
        json!({"rule": rule, "severity": severity, "file": file, "line": 1, "column": 1, "message": message})
    }

    // frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
    // frob:tests crates/gob-product/src/check.rs::lines_of
    #[test]
    fn every_no_detector_row_folds_into_one_summary_line() {
        let doc = json!({"findings": [
            row("CAST001", "unresolved", "a.rs", "CAST001 has no rust detector, so a.rs cannot be judged"),
            row("RES001", "unresolved", "a.rs", "RES001 has no rust detector, so a.rs cannot be judged"),
            row("RES001", "unresolved", "b.py", "RES001 has no python detector, so b.py cannot be judged"),
            row("ERR001", "error", "a.rs", "unwrap"),
        ]});
        assert_eq!(
            lines_of("grimble", &doc),
            [
                "a.rs:1:1: error ERR001 unwrap",
                "unresolved: 3 rule/language pair(s) have no detector for python, rust; those files are not judged by those rules (`grimble check --json` lists each)",
            ]
        );
    }

    // frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
    // frob:tests crates/gob-product/src/check.rs::no_detector_of
    #[test]
    fn a_no_roles_row_folds_by_the_file_extension() {
        let row = row(
            "TIME001",
            "unresolved",
            "web/a.ts",
            "web/a.ts has no clock roles, so TIME001 cannot be decided",
        );
        assert_eq!(
            no_detector_of(&row),
            Some(("TIME001".to_owned(), "ts".to_owned()))
        );
    }

    // frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
    // frob:tests crates/gob-product/src/check.rs::verdict
    #[test]
    fn a_failing_run_with_no_error_names_the_required_rules_and_a_command() {
        let c = gob_check::Counts {
            error: 0,
            unresolved: 12,
        };
        let text = verdict("grimble", c, 1, &["VET008".to_owned()]);
        assert!(!text.contains("0 error"), "{text}");
        assert!(
            text.contains("VET008") && text.contains("`grimble explain VET008`"),
            "{text}"
        );
    }

    // frob:ticket 01M9G9VFXVV3TG7ENTS9KFS1EG
    // frob:tests crates/gob-product/src/check.rs::verdict
    #[test]
    fn a_run_with_errors_keeps_the_count_line() {
        let c = gob_check::Counts {
            error: 2,
            unresolved: 3,
        };
        assert_eq!(
            verdict("grimble", c, 1, &["VET008".to_owned()]),
            "2 error(s), 3 unresolved (1 required)"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    fn member(rule: &str, severity: &str, n: usize, root: Option<&str>, message: &str) -> Value {
        json!({
            "rule": rule, "severity": severity, "file": "m.grmb", "line": 3, "column": 1,
            "message": message, "parent": "claim/crate_fence", "root": root,
            "anchor": format!("claim/crate_fence[a{n}, b]"), "required": null,
        })
    }

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    fn refuted_doc() -> Value {
        let mut findings: Vec<Value> = (0..34)
            .map(|n| {
                member(
                    "CLAIM001",
                    "error",
                    n,
                    Some("flow/time_on_stats"),
                    "refuted",
                )
            })
            .collect();
        findings.push(member(
            "CLAIM001",
            "error",
            99,
            Some("flow/other"),
            "refuted alone",
        ));
        json!({ "findings": findings })
    }

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    #[test]
    fn a_claim_with_34_refuted_members_prints_one_block() {
        let doc = refuted_doc();
        let lines = lines_of("grimble", &doc);
        assert_eq!(lines.len(), 2, "{lines:#?}");
        assert_eq!(
            lines[0],
            "m.grmb:3:1: error CLAIM001 claim crate_fence: 34 members refuted by 1 edge\n  root    flow/time_on_stats\n  breaks  crate_fence[a0, b], crate_fence[a1, b], crate_fence[a2, b], crate_fence[a3, b], crate_fence[a4, b], ... (34; --json lists all)\n  or      accept one member: accept CLAIM001 on crate_fence[a0, b] owner= until= because=\n  see     `grimble explain claim crate_fence`; `--json` lists every member with its `parent` and `root`"
        );
        assert_eq!(
            doc["findings"].as_array().map(Vec::len),
            Some(35),
            "the document keeps every member"
        );
    }

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    #[test]
    fn a_lone_refuted_member_prints_a_line() {
        let lines = lines_of("grimble", &refuted_doc());
        assert_eq!(lines[1], "m.grmb:3:1: error CLAIM001 refuted alone");
    }

    // frob:ticket 01MB9EGK16101RMN3WAB9R9ZVW
    // frob:tests crates/gob-product/src/claim_fold.rs::member_name
    #[test]
    fn a_member_row_without_an_anchor_is_named_from_its_message() {
        use crate::claim_fold::member_name;
        let msg =
            "`never a depends on b` (attr layer 1 <= 2) is refuted by the declared flow path f";
        assert_eq!(
            member_name("claim/crate_fence", None, msg).as_deref(),
            Some("crate_fence[a, b]")
        );
        assert_eq!(
            member_name("claim/c", Some("claim/c[x, y]"), msg).as_deref(),
            Some("c[x, y]")
        );
        assert_eq!(member_name("claim/c", None, "no pair here"), None);
    }

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    fn undecided_lines() -> Vec<String> {
        let mut findings: Vec<Value> = (0..3)
            .map(|n| {
                member(
                    "CLAIM003",
                    "unresolved",
                    n,
                    None,
                    &format!(
                        "`never a{n} depends on b` (attr layer 1 <= 2): a has a May edge (x.rs:8)"
                    ),
                )
            })
            .collect();
        findings.push(member(
            "CLAIM003",
            "unresolved",
            7,
            None,
            "`never a7 depends on b` (attr layer 1 <= 2): c has a May edge (y.rs:9)",
        ));
        lines_of("grimble", &json!({ "findings": findings }))
    }

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    #[test]
    fn undecided_members_with_one_reason_fold_to_one_block() {
        let lines = undecided_lines();
        assert_eq!(lines.len(), 2, "{lines:#?}");
        assert!(
            lines[0].contains("claim crate_fence: 3 members undecided: a has a May edge (x.rs:8)"),
            "{}",
            lines[0]
        );
    }

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    #[test]
    fn an_undecided_member_with_another_reason_stays_alone() {
        let lines = undecided_lines();
        assert!(
            lines[1].starts_with("m.grmb:3:1: unresolved CLAIM003 `never a7"),
            "{}",
            lines[1]
        );
    }

    // frob:ticket 01MB9EGGX04CK3PZ5KPZHHJ14G
    #[test]
    fn the_reason_drops_the_members_own_nodes() {
        use crate::claim_fold::reason_of;
        assert_eq!(
            reason_of(
                "(attr layer 1 <= 2) no declared flow path from `a` to `b`, but the model has holes"
            ),
            "no declared flow path is known, but the model has holes"
        );
        assert_eq!(
            reason_of("(n) `a depends on b`: an operand resolves to no node"),
            "an operand resolves to no node"
        );
        assert_eq!(reason_of("plain"), "plain");
    }
}
