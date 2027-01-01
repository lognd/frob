//! The shared half of the `explain` verb: look a rule page up, suggest near ids, page it.
//!
//! The pages are the generated `docs/reference/rules/<ID>.md` files, embedded in each product's
//! binary through [`rule_pages!`]; one source feeds the web reference, the terminal and the JSON
//! `data` (docs/design/shared/cli-contract.md section 1, 5.1 and 6). A product registers a thin verb that calls
//! [`Cli::explain`](crate::Cli::explain) with its own page table; error codes and verb paths are
//! answered from the registry (`explain_entry`).
// frob:ticket 01M952AEW2F9WCHMWWMM4VNWEH

// frob:ticket 01M3ZX7ZD77ZW385N5B992NX3A

use std::io::IsTerminal;
use std::time::Duration;

use gob_exec::{Limits, Program, Runner, Spec};
use schemars::JsonSchema;
use serde::Serialize;

use crate::{CliError, Context, FormatChoice, Payload};

/// How many near ids an unknown-id error offers.
const SUGGESTIONS: usize = 3;

/// Edit distance at or under which an id counts as a near miss.
const NEAR: usize = 3;

/// One embedded rule page: the rule id and the full generated markdown.
pub type Page = (&'static str, &'static str);

/// Embed the generated rule pages named by id, as a `&'static [Page]` table.
///
/// The pages are read from `embedded/docs/reference/rules/` of the calling crate: copies of the
/// repository pages that `cargo dev gen embedded` writes (and GEN001 checks), so the packaged
/// crate holds them.
#[macro_export]
macro_rules! rule_pages {
    ($($id:literal),* $(,)?) => {
        &[$((
            $id,
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/embedded/docs/reference/rules/",
                $id,
                ".md"
            )),
        )),*] as &'static [$crate::Page]
    };
}

/// The positional id every product's `explain` verb takes: one or more words.
#[derive(Debug, Clone, clap::Args)]
#[command(about = None, long_about = None)]
pub struct ExplainArgs {
    // frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
    /// A rule id (`TODO001`), an error code (`E-NO-CONFIG`) or a verb path (`land`, `ticket new`).
    #[arg(
        value_name = "ID",
        required = true,
        num_args = 1..,
        help = "A rule id (TODO001), an error code (E-NO-CONFIG) or a verb path (land, ticket new)"
    )]
    pub id: Vec<String>,
}

impl ExplainArgs {
    /// The words of the id joined by single spaces (`ticket new`).
    pub fn joined(&self) -> String {
        self.id.join(" ")
    }
}

/// Output of `explain`: the rule id and its full page.
#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ExplainData {
    /// The canonical (upper-case) rule id.
    pub id: String,
    /// The full rule page, markdown.
    pub page: String,
}

/// The ids of `pages` closest to `wanted` (upper-case), best first, at most `SUGGESTIONS`.
// frob:ticket 01M9R5EM9XMGQV2W12H3GFCG9Q
pub fn closest(pages: &[Page], wanted: &str) -> Vec<&'static str> {
    let ids: Vec<&'static str> = pages.iter().map(|(id, _)| *id).collect();
    near_ids(&ids, wanted)
}

// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
/// Edit distance from `id` to the upper-cased `wanted`, a prefix either way counting as one edit.
fn distance_to(id: &str, wanted: &str) -> usize {
    let upper = id.to_ascii_uppercase();
    let d = gob_text::edit_distance(&upper, wanted);
    if upper.starts_with(wanted) || wanted.starts_with(&upper) {
        d.min(1)
    } else {
        d
    }
}

// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7
// frob:ticket 01MB716PMHJH28XXGH4MS1X3NA
// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// The ids of `known` closest to `wanted`, compared upper-case, best first, at most `SUGGESTIONS`.
///
/// A near miss is within `NEAR` edits and one edit per three typed characters plus one, so a
/// short word is not matched to every short verb; a prefix either way counts as one edit.
pub fn near_ids(known: &[&'static str], wanted: &str) -> Vec<&'static str> {
    let wanted = wanted.trim().to_ascii_uppercase();
    let limit = NEAR.min(1 + wanted.chars().count() / 3);
    best_ids(scored_within(known, &wanted, limit))
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// Each of `known` with its distance to `wanted`, kept when within `limit` edits.
fn scored_within(known: &[&'static str], wanted: &str, limit: usize) -> Vec<(usize, &'static str)> {
    known
        .iter()
        .map(|id| (distance_to(id, wanted), *id))
        .filter(|(d, _)| *d <= limit)
        .collect()
}

// frob:ticket 01MB7SVHRSH2TG3K76FTTC1Z7A
/// The ids of `scored`, best first and without repeats, at most `SUGGESTIONS`.
fn best_ids(mut scored: Vec<(usize, &'static str)>) -> Vec<&'static str> {
    scored.sort_unstable();
    scored.dedup_by_key(|(_, id)| *id);
    scored
        .into_iter()
        .take(SUGGESTIONS)
        .map(|(_, id)| id)
        .collect()
}

/// Find the page for `id` (any case), or the usage error naming the closest ids.
///
/// # Errors
///
/// `CliError::Usage` (exit 2) with a did-you-mean when `id` is not in `pages`.
pub fn find(pages: &[Page], id: &str) -> Result<(&'static str, &'static str), CliError> {
    let wanted = id.trim().to_ascii_uppercase();
    if let Some((found, page)) = pages.iter().find(|(known, _)| *known == wanted) {
        return Ok((found, page));
    }
    let near = closest(pages, &wanted);
    tracing::debug!(id = %wanted, near = near.len(), "explain: unknown rule id");
    let message = if near.is_empty() {
        format!("no rule `{}`; see docs/reference/rules", id.trim())
    } else {
        let list = near
            .iter()
            .map(|n| format!("`{n}`"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("no rule `{}`; did you mean {list}?", id.trim())
    };
    Err(CliError::Usage(message))
}

/// The pager program and its arguments: `$PAGER` when set and non-blank, else `less -R`.
pub fn pager_command(env_pager: Option<&str>) -> (String, Vec<String>) {
    let mut words = env_pager
        .map(str::split_whitespace)
        .into_iter()
        .flatten()
        .map(str::to_owned);
    match words.next() {
        Some(name) => (name, words.collect()),
        None => ("less".to_owned(), vec!["-R".to_owned()]),
    }
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Show `page` in the pager; false when no pager could run (the caller prints plainly).
fn page_it(id: &str, page: &str) -> bool {
    let Some(tmp) = stage_page(id, page) else {
        return false;
    };
    let ran = run_pager(&tmp);
    if let Err(e) = std::fs::remove_file(&tmp) {
        tracing::debug!(error = %e, "explain: staged page already gone");
    }
    ran
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Writes `page` to a private file the pager can open; `None` when it cannot be staged.
fn stage_page(id: &str, page: &str) -> Option<std::path::PathBuf> {
    let tmp = std::env::temp_dir().join(format!("explain-{}-{id}.md", std::process::id()));
    // Staged and renamed into place: a symlink planted at the predictable name is replaced, never followed.
    if let Err(e) = gob_fs::write_atomic_private(&tmp, page.as_bytes()) {
        tracing::debug!(error = %e, "explain: cannot stage the page for the pager");
        return None;
    }
    Some(tmp)
}

// frob:ticket 01MB6VTA2NPB3Z0YPZ4772XKXX
/// Runs the `$PAGER` (or `less -R`) on the staged file at `tmp`; false when no pager could run.
fn run_pager(tmp: &std::path::Path) -> bool {
    let env = std::env::var("PAGER").ok();
    let (name, mut args) = pager_command(env.as_deref());
    args.push(gob_path::Shown::with_home(tmp, None).to_string());
    let spec = Spec {
        program: Program::Tool { name },
        args,
        cwd: None,
        env: Vec::new(),
        timeout: Duration::from_secs(3600),
        // Not captured: the pager owns the terminal.
        capture: false,
    };
    match Runner::new(Limits { jobs: 1 }).run(&spec) {
        Ok(_) => true,
        Err(e) => {
            tracing::debug!(error = %e, "explain: no pager; printing");
            false
        }
    }
}

/// The payload of rule page `page` of `id`: JSON carries it in `data`; text prints it plainly,
/// or through the pager on a terminal (then nothing is printed).
pub(crate) fn rule_payload(ctx: &Context, id: &str, page: &str) -> Payload<ExplainData> {
    let data = ExplainData {
        id: id.to_owned(),
        page: page.to_owned(),
    };
    let on_tty = ctx.format == FormatChoice::Text && std::io::stdout().is_terminal();
    if !ctx.json && !ctx.quiet && on_tty && page_it(id, page) {
        tracing::debug!(id, "explain: paged");
        return Payload::new(data).with_rendered(Vec::new());
    }
    tracing::debug!(id, "explain: printed");
    let rows = vec![page.trim_end_matches('\n').to_owned()];
    Payload::new(data).with_rendered(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGES: &[Page] = &[
        ("TODO001", "# one\n"),
        ("TODO002", "# two\n"),
        ("SYS001", "# s\n"),
    ];

    // frob:tests crates/gob-cli/src/explain.rs::find
    #[test]
    fn a_known_id_in_any_case_finds_its_page() {
        assert_eq!(find(PAGES, "todo001").map(|p| p.1).ok(), Some("# one\n"));
    }

    // frob:tests crates/gob-cli/src/explain.rs::find
    #[test]
    fn an_unknown_id_is_a_usage_error_naming_the_closest_ids() {
        let err = find(PAGES, "TODO01").expect_err("unknown");
        assert_eq!(err.exit_code(), crate::ExitCode::Usage);
        let text = err.to_string();
        assert!(text.contains("`TODO001`"), "{text}");
        assert!(!text.contains("SYS001"), "{text}");
    }

    // frob:tests crates/gob-cli/src/explain.rs::find
    #[test]
    fn a_far_id_gets_no_suggestion() {
        let text = find(PAGES, "ZZZZZZZZ").expect_err("unknown").to_string();
        assert!(!text.contains("did you mean"), "{text}");
    }

    // frob:tests crates/gob-cli/src/explain.rs::near_ids
    #[test]
    fn a_short_word_is_not_matched_to_every_short_verb() {
        assert_eq!(near_ids(&["land", "ack", "init"], "lnd"), ["land"]);
        assert!(near_ids(&["ack", "init"], "zz").is_empty());
    }

    // frob:tests crates/gob-cli/src/explain.rs::pager_command
    #[test]
    fn the_pager_is_pager_env_then_less_dash_r() {
        assert_eq!(
            pager_command(Some("most -s")),
            ("most".to_owned(), vec!["-s".to_owned()])
        );
        assert_eq!(
            pager_command(Some("  ")),
            ("less".to_owned(), vec!["-R".to_owned()])
        );
        assert_eq!(
            pager_command(None),
            ("less".to_owned(), vec!["-R".to_owned()])
        );
    }
}
