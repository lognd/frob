//! On-disk layouts of the ledger and the pure path rules of the ticket-branch layout.
//!
//! Design: `tickets.md` section 2.1 and `tickets.md` section 11.1 (decision D79). On the
//! ticket branch a ticket file lives at `<top-epic-slug>/<ticket-slug>.md` and its events
//! at `.events/<ULID>/<event>.toml`; the ULID in the frontmatter stays canonical and no
//! reader ever resolves an id through a path. The legacy layout, `tickets/<ULID>/ticket.md`
//! plus `tickets/<ULID>/events/`, stays readable until the fold reads the new one.

use crate::id::TicketId;
use crate::model::TicketType;

/// Directory of event logs on the ticket branch, one `<ULID>` subdirectory per ticket.
pub const EVENTS_DIR: &str = ".events";
/// Directory of tickets that have no epic.
pub const UNFILED_DIR: &str = "_unfiled";
/// File name of a top epic's own ticket inside its directory.
pub const EPIC_FILE: &str = "EPIC.md";
/// The `.gitattributes` attribute that routes a ledger document to the frob merge driver.
pub const MERGE_DRIVER_ATTR: &str = "merge=frob-ledger";
/// Longest ticket slug, cut on a word boundary.
pub const SLUG_MAX: usize = crate::slug::SLUG_MAX_LEN;

/// Which storage layout a ledger reads and writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    /// `tickets/<ULID>/ticket.md` and `tickets/<ULID>/events/` under the configured directory.
    #[default]
    Dir,
    /// `<top-epic-slug>/<slug>.md` and `.events/<ULID>/` at the root of the ticket branch.
    Branch,
}

/// The slug of `title` per `tickets.md` 11.1; an empty result becomes the handle without `~`.
///
/// Delegates to [`crate::slug::slugify`], the single implementation of the slug rules.
// frob:ticket 01M3ZX82FBZHFCX6P69NRTFCH7
#[must_use]
pub fn title_slug(title: &str, handle_fallback: &str) -> String {
    crate::slug::slugify(title, handle_fallback)
}

/// Ticket-branch path of a ticket from its type, slug and the slug of its top epic.
///
/// `top_epic` is the directory slug of the outermost epic ancestor (sub-epics never get a
/// directory). A ticket that is itself an epic with no epic ancestor is `<slug>/EPIC.md`;
/// a ticket with no epic at all is `_unfiled/<slug>.md`.
#[must_use]
pub fn branch_ticket_path(ty: TicketType, slug: &str, top_epic: Option<&str>) -> String {
    match (top_epic, ty) {
        (Some(dir), _) => format!("{dir}/{slug}.md"),
        (None, TicketType::Epic) => format!("{slug}/{EPIC_FILE}"),
        (None, _) => format!("{UNFILED_DIR}/{slug}.md"),
    }
}

/// The directory of the event files of `id` on the ticket branch.
#[must_use]
pub fn branch_events_dir(id: TicketId) -> String {
    format!("{EVENTS_DIR}/{id}")
}

/// The top-level directory of the generated index pages (`indexes/ready.md`, `indexes/by-status.md`, ...),
/// which are views of the tickets and never tickets themselves.
// frob:ticket 01M8M95BQYQ4BRCEBY9BMTYJ7P
const GENERATED_INDEX_DIR: &str = "indexes/";

/// Whether `path` names a generated README or index page (`README.md`, `index.md`, `_index.md`
/// at any depth), which is documentation beside tickets and never read as one.
fn is_index_page(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    ["README.md", "index.md", "_index.md"]
        .iter()
        .any(|n| name.eq_ignore_ascii_case(n))
}

/// Whether `path` (branch-relative) can be a ticket file: a markdown file exactly one directory
/// deep (`<dir>/<slug>.md`, never milestone or cycle objects below it) outside dot directories
/// that is not the generated front page.
#[must_use]
pub fn is_branch_ticket_candidate(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        && !is_index_page(path)
        && !path.starts_with(GENERATED_INDEX_DIR)
        && !path.starts_with('.')
        && path.matches('/').count() == 1
}

/// The ticket id named by the `id = "<ULID>"` line of a ticket file's frontmatter, even when the
/// rest of the file no longer parses (conflict markers, a hand edit).
///
/// Identity lives in the frontmatter ULID, never in the path (`tickets.md` 11.1); this is the
/// lenient reader the merge driver and the doctor use when [`crate::doc::parse`] fails.
#[must_use]
pub fn peek_ticket_id(text: &str) -> Option<TicketId> {
    let rest = text
        .strip_prefix("+++\n")
        .or_else(|| text.strip_prefix("+++\r\n"))?;
    for line in rest.lines() {
        if line.trim_end() == "+++" {
            break;
        }
        if let Some(value) = line.trim_end().strip_prefix("id = \"")
            && let Some(id) = value.strip_suffix('"').and_then(|v| v.parse().ok())
        {
            return Some(id);
        }
    }
    None
}

/// The `.gitattributes` lines that route ledger documents of `layout` to the frob merge driver.
///
/// `dir` is the legacy ledger directory (`[tickets] dir`); the ticket branch holds tickets at
/// `<dir-slug>/<slug>.md`, one directory deep, and never in dot directories or at the root.
#[must_use]
pub fn attribute_patterns(layout: Layout, dir: &str, driver_attr: &str) -> Vec<String> {
    match layout {
        Layout::Dir => vec![
            format!("{dir}/**/ticket.md {driver_attr}"),
            format!("{dir}/_milestones/*/milestone.md {driver_attr}"),
            format!("{dir}/_cycles/*/cycle.md {driver_attr}"),
        ],
        Layout::Branch => vec![format!("*/*.md {driver_attr}")],
    }
}

/// File globs of the ticket branch that hold ledger text: ticket documents and event records.
const BRANCH_EOL_GLOBS: [&str; 2] = ["*.md", "*.toml"];
/// Attribute words pinning a checkout to LF whatever `core.autocrlf` says.
const EOL_ATTRS: &str = "text eol=lf";

/// The LF-pin lines (`<glob> text eol=lf`) of the ticket branch that `existing` `.gitattributes` text does not already settle.
///
/// A glob counts as settled when any existing line for it carries an `eol=` attribute, so a
/// hand-set `eol=crlf` is respected and a second pass yields nothing.
// frob:ticket 01M5J931Y2JCF9J0XFVRP71BER
#[must_use]
pub fn missing_eol_pins(existing: &str) -> Vec<String> {
    BRANCH_EOL_GLOBS
        .iter()
        .filter(|glob| {
            !existing.lines().any(|line| {
                let mut words = line.split_whitespace();
                words.next() == Some(**glob) && words.any(|w| w.starts_with("eol="))
            })
        })
        .map(|g| format!("{g} {EOL_ATTRS}"))
        .collect()
}

/// The `.gitattributes` text of the ticket branch: the merge-driver patterns, then the LF pin.
///
/// The branch holds only frob-owned text, so the pin is unconditional: it needs no `core.autocrlf`
/// probe and cannot race a config change.
// frob:ticket 01M5HYRXMB54SZ7KN3W6EQFB65
#[must_use]
pub fn branch_gitattributes(dir: &str) -> String {
    let mut lines = attribute_patterns(Layout::Branch, dir, MERGE_DRIVER_ATTR);
    lines.extend(BRANCH_EOL_GLOBS.iter().map(|g| format!("{g} {EOL_ATTRS}")));
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M3ZX82Q2N145P3DWVVY4E868
    #[test]
    fn slugs_follow_the_title() {
        assert_eq!(title_slug("Hello, World -- v2!", "abc"), "hello-world-v2");
        assert_eq!(title_slug("!!!", "abc1234"), "abc1234");
        let long = "word ".repeat(30);
        let s = title_slug(&long, "x");
        assert!(s.len() <= SLUG_MAX && s.ends_with("word"), "{s}");
    }

    // frob:ticket 01M3ZX82Q2N145P3DWVVY4E868
    #[test]
    fn paths_are_flat_under_the_top_epic() {
        assert_eq!(
            branch_ticket_path(TicketType::Task, "a", Some("epic")),
            "epic/a.md"
        );
        assert_eq!(
            branch_ticket_path(TicketType::Epic, "epic", None),
            "epic/EPIC.md"
        );
        assert_eq!(
            branch_ticket_path(TicketType::Task, "a", None),
            "_unfiled/a.md"
        );
        assert!(is_branch_ticket_candidate("epic/a.md"));
        assert!(!is_branch_ticket_candidate(".events/x/y.toml"));
        assert!(!is_branch_ticket_candidate("README.md"));
        assert!(!is_branch_ticket_candidate("epic/README.md"));
        assert!(!is_branch_ticket_candidate("epic/_index.md"));
        assert!(!is_branch_ticket_candidate("_milestones/x/milestone.md"));
    }

    // frob:ticket 01M3ZX82TWWY2616S1Q5N48KNK
    #[test]
    fn the_id_is_peeked_from_a_conflicted_file() {
        let id = TicketId::mint();
        let text = format!("+++\ntitle = \"x\"\nid = \"{id}\"\n<<<<<<< ours\n+++\nid = \"zzz\"\n");
        assert_eq!(peek_ticket_id(&text), Some(id));
        assert_eq!(peek_ticket_id("no fence\nid = \"x\"\n"), None);
    }

    // frob:ticket 01M3ZX82TWWY2616S1Q5N48KNK
    #[test]
    fn attribute_patterns_follow_the_layout() {
        let dir = attribute_patterns(Layout::Dir, "tickets", "merge=frob-ledger");
        assert_eq!(dir[0], "tickets/**/ticket.md merge=frob-ledger");
    }

    // frob:ticket 01M3ZX82TWWY2616S1Q5N48KNK
    #[test]
    fn attribute_patterns_follow_the_layout_part_2() {
        let branch = attribute_patterns(Layout::Branch, "tickets", "merge=frob-ledger");
        assert_eq!(branch, vec!["*/*.md merge=frob-ledger".to_owned()]);
    }

    // frob:ticket 01M4A61GB9Y9M45R78K2Z70Y1B
    #[test]
    fn the_branch_gitattributes_holds_the_branch_pattern() {
        assert_eq!(
            branch_gitattributes("tickets"),
            "*/*.md merge=frob-ledger\n*.md text eol=lf\n*.toml text eol=lf\n"
        );
    }
}
