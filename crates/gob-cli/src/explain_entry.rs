//! `explain` beyond rule pages: an error code or a verb path answered from the registry (its
//! one-liner, `Next:`, `Learn:` and `Example:` lines), every answer ending in a next step, and the
//! did-you-mean refusal for an id that names nothing (docs/design/shared/discoverability.md
//! section 6, slice DS9).
//!
//! Nothing here is written by hand: a verb's page is its `#[command]` summary and breadcrumbs, a
//! code's page its [`ErrorDoc`](crate::ErrorDoc), so `explain land` and `land --help` cannot disagree.
// frob:ticket 01MA5Z10HQF3R5F20KT32PMFZ7

use gob_diagnostics::{Refusal, RefusalClass, RemedyCommand};

use crate::crumbs::Crumbs;
use crate::error_doc::{ErrorDoc, error_doc, error_docs};
use crate::explain::{ExplainData, Page, find, near_ids, rule_payload};
use crate::next_command::example_command;
use crate::{Cli, CliError, Context, Outcome, Payload};

/// The verb whose breadcrumbs say where to go after a rule page.
const EXPLAIN: &str = "explain";

impl Cli {
    /// Answer `explain ID` with `pages` as the product's rule table: a rule page, else an error
    /// code or verb path of this CLI, else a usage refusal naming the closest known ids.
    ///
    /// # Errors
    ///
    /// `E-USAGE` (exit 2) when `id` names no rule, error code or verb.
    pub fn explain(&self, ctx: &Context, pages: &[Page], id: &str) -> Outcome<ExplainData> {
        if let Ok((found, page)) = find(pages, id) {
            return Ok(self.explain_rule(ctx, found, page));
        }
        self.explain_entry(id)
            .ok_or_else(|| self.unknown_id(id, &page_ids(pages)))
    }

    /// The payload of rule page `page` of `id`, whose next step is the `explain` verb's own `next`.
    pub fn explain_rule(&self, ctx: &Context, id: &str, page: &str) -> Payload<ExplainData> {
        self.with_explain_next(rule_payload(ctx, id, page))
    }

    /// `payload` ending in the `explain` verb's own `next` (a product's other `explain` views use it).
    pub fn with_explain_next<T>(&self, payload: Payload<T>) -> Payload<T> {
        match self.crumbs_of(EXPLAIN).and_then(|c| c.next) {
            Some(next) => self.with_next_text(payload, next),
            None => payload,
        }
    }

    /// The page of the error code or verb path `id` of this CLI, `None` when it is neither.
    pub fn explain_entry(&self, id: &str) -> Option<Payload<ExplainData>> {
        let id = id.trim();
        if let Some(doc) = error_doc(self.product, id) {
            return Some(self.error_page(doc));
        }
        self.verb_page(&id.to_ascii_lowercase())
    }

    /// The usage refusal for an `id` that names nothing: the closest of `rules`, this product's
    /// error codes and its verb paths, with `explain <closest>` as the next command.
    pub fn unknown_id(&self, id: &str, rules: &[&'static str]) -> CliError {
        let near = near_ids(&self.explain_ids(rules), id);
        tracing::debug!(id, near = near.len(), "explain: unknown id");
        let mut refusal = Refusal::new(
            "E-USAGE",
            RefusalClass::UsageError,
            unknown_message(id.trim(), &near),
        );
        if let Some(best) = near.first() {
            refusal = refusal.with_command(RemedyCommand::new(self.product, EXPLAIN).arg(*best));
        }
        refusal.into()
    }

    /// Every id `explain` answers besides `rules`: the product's error codes, live verbs and groups.
    fn explain_ids(&self, rules: &[&'static str]) -> Vec<&'static str> {
        let codes = error_docs(self.product).into_iter().map(|d| d.code);
        let verbs = self
            .verbs
            .iter()
            .filter(|v| v.meta.deprecated.is_none())
            .map(|v| v.meta.verb);
        let groups = self.groups.iter().map(|g| g.path);
        rules
            .iter()
            .copied()
            .chain(codes)
            .chain(verbs)
            .chain(groups)
            .collect()
    }

    /// The page of error code `doc`; its next step is the code's `next`.
    fn error_page(&self, doc: &ErrorDoc) -> Payload<ExplainData> {
        let rows = page_rows(self.product, doc.code, doc.summary, &doc.crumbs());
        tracing::debug!(code = doc.code, "explain: error code");
        self.with_next_text(entry_payload(doc.code, rows), doc.next)
    }

    /// The page of the live verb or verb group at `path`; its next step is the page's example.
    fn verb_page(&self, path: &str) -> Option<Payload<ExplainData>> {
        let (summary, crumbs) = self.page_doc(path)?;
        let rows = page_rows(
            self.product,
            &format!("{} {path}", self.product),
            summary,
            &crumbs,
        );
        tracing::debug!(path, "explain: verb");
        let payload = entry_payload(path, rows);
        Some(match self.example_of(path).and_then(|e| e.command) {
            Some(command) => payload.with_next(command),
            None => payload,
        })
    }

    /// The one-liner and breadcrumbs of the live verb, else the verb group, at `path`.
    fn page_doc(&self, path: &str) -> Option<(&'static str, Crumbs)> {
        let verb = self
            .verbs
            .iter()
            .find(|v| v.meta.verb == path && v.meta.deprecated.is_none())
            .map(|v| (v.meta.summary, v.meta.crumbs));
        verb.or_else(|| {
            self.groups
                .iter()
                .find(|g| g.path == path)
                .map(|g| (g.summary, g.crumbs))
        })
    }

    /// `payload` with `text` (a command without the product word) as its next command, when it parses.
    fn with_next_text<T>(&self, payload: Payload<T>, text: &str) -> Payload<T> {
        if let Some(command) = example_command(&self.build(false), self.product, text) {
            return payload.with_next(command);
        }
        tracing::debug!(text, "explain: next step does not parse; none attached");
        payload
    }
}

/// The rows of a registry page: `<title>: <summary>`, then the breadcrumb lines.
fn page_rows(product: &str, title: &str, summary: &str, crumbs: &Crumbs) -> Vec<String> {
    let mut rows = vec![format!("{title}: {summary}")];
    if let Some(lines) = crumbs.epilogue(product) {
        rows.extend(lines.lines().map(str::to_owned));
    }
    rows
}

/// A registry page as `explain` data: the id and the rows, printed as they are.
fn entry_payload(id: &str, rows: Vec<String>) -> Payload<ExplainData> {
    let data = ExplainData {
        id: id.to_owned(),
        page: rows.join("\n"),
    };
    Payload::new(data).with_rendered(rows)
}

/// The ids of a rule page table.
fn page_ids(pages: &[Page]) -> Vec<&'static str> {
    pages.iter().map(|(id, _)| *id).collect()
}

/// The refusal message for `id`, naming the `near` ids when there are any.
fn unknown_message(id: &str, near: &[&str]) -> String {
    if near.is_empty() {
        return format!("no rule, error code or verb `{id}`; see docs/reference/rules");
    }
    let list = near
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("no rule, error code or verb `{id}`; did you mean {list}?")
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/gob-cli/src/explain_entry.rs::page_rows
    #[test]
    fn a_registry_page_is_the_summary_then_the_breadcrumbs() {
        let crumbs = Crumbs {
            next: Some("next"),
            topic: Some("tickets"),
            example: Some("land <ticket>"),
        };
        assert_eq!(
            page_rows("p", "p land", "Use when done.", &crumbs),
            [
                "p land: Use when done.",
                "Next: p next",
                "Learn: p tutorial tickets",
                "Example: p land <ticket>",
            ]
        );
    }

    // frob:tests crates/gob-cli/src/explain_entry.rs::unknown_message
    #[test]
    fn an_unknown_id_names_the_near_ids_or_says_where_to_look() {
        assert!(unknown_message("lnd", &["land"]).ends_with("did you mean `land`?"));
        assert!(!unknown_message("zz", &[]).contains("did you mean"));
    }
}
