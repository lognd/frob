//! The text-keyed pin readers of `frob refactor list`: held ticket scopes (row 8), `.grmb` `owns`, accepts and grants
//! (rows 6 and 7) and doc links (row 12), each over the owner's loader (docs/design/shared/refactoring.md section 3).

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP

use std::path::Path;

use frob_ledger::Ledger;
use frob_ledger::index::ListFilter;
use frob_ledger::model::Category;
use gob_walk::FileEntry;

use crate::refactor_pins::{MANUAL, Pin, REWRITE, line_at};
use crate::refactor_target::Target;

/// The categories whose scope is still live: queued and being worked.
const OPEN: [Category; 2] = [Category::Todo, Category::InProgress];

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 8: open tickets whose scope globs cover the target.
///
/// # Errors
///
/// The ledger's failure text when the ticket view cannot be read.
pub fn scope_pins(ledger: &Ledger, target: &Target) -> Result<Vec<Pin>, String> {
    let mut out = Vec::new();
    for category in OPEN {
        let filter = ListFilter {
            category: Some(category),
            ..ListFilter::default()
        };
        let ids: Vec<_> = ledger
            .list(&filter)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|s| s.id)
            .collect();
        for view in ledger.show_many(&ids).map_err(|e| e.to_string())?.values() {
            let handle = &view.summary.handle;
            for glob in view
                .ticket
                .front
                .scope
                .iter()
                .filter(|g| target.hits_glob(g))
            {
                out.push(
                    Pin::new(8, "ticket-scope", "tickets", &format!("{handle} {glob}"), REWRITE, "the ticket's frozen scope covers the old path; widen it to the new path before editing there")
                        .run(&format!("frob lease widen {handle} --from-diff")),
                );
            }
        }
    }
    Ok(out)
}

/// Whether `path` ends in `.ext`, ignoring case.
fn has_ext(path: &str, ext: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// The quoted strings of `text`, in order.
fn quoted(text: &str) -> impl Iterator<Item = &str> {
    text.split('"').skip(1).step_by(2)
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// The clauses of a `.grmb` text as `(byte offset, clause text)`: split at `;`, `{` and `}` outside quotes and `//` comments.
fn clauses(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let (mut start, mut in_str, mut in_comment) = (0, false, false);
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if in_comment {
            in_comment = c != '\n';
            if !in_comment {
                start = i + 1;
            }
        } else if in_str {
            in_str = c != '"';
        } else if c == '"' {
            in_str = true;
        } else if c == '/' && chars.peek().is_some_and(|&(_, n)| n == '/') {
            in_comment = true;
            out.push((start, &text[start..i]));
        } else if matches!(c, ';' | '{' | '}') {
            out.push((start, &text[start..i]));
            start = i + 1;
        }
    }
    out.push((start, &text[start..]));
    out
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Pins one `.grmb` clause holds: an `owns` glob covering the target, or an accept or grant string naming it.
fn clause_pins(file: &str, text: &str, at: usize, clause: &str, target: &Target) -> Vec<Pin> {
    let body = clause.trim_start();
    let line = line_at(text, at + (clause.len() - body.len()));
    let head = body.lines().next().unwrap_or_default().trim();
    let word = body.split_whitespace().next().unwrap_or_default();
    match word {
        "owns" => quoted(body)
            .find(|q| target.hits_glob(q))
            .map(|glob| {
                Pin::new(6, "owns", file, glob, MANUAL, "after the move the new path must match exactly one `owns` glob; widening one is a reviewed decision, never an automatic edit")
                    .at(line)
                    .run("grimble check")
            })
            .into_iter()
            .collect(),
        "accept" if quoted(body).any(|q| target.hits_key(q)) => vec![
            Pin::new(7, "accept", file, head, REWRITE, "edit the `at \"path::symbol\"` string to the new address; the accept's approval is judged again at the new site")
                .at(line),
        ],
        "may" if quoted(body).any(|q| target.hits_key(q) || target.hits_glob(q)) => vec![
            Pin::new(7, "grant", file, head, MANUAL, "a grant naming the path is never edited automatically: widening needs a reviewed decision")
                .at(line),
        ],
        _ => Vec::new(),
    }
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Rows 6 and 7: `owns` globs, accepts and grants of every `.grmb` file in `files`, read as text so the frob product needs no grimble crate.
pub fn grmb_pins(root: &Path, files: &[FileEntry], target: &Target) -> Vec<Pin> {
    let mut out = Vec::new();
    for entry in files.iter().filter(|f| has_ext(&f.path, "grmb")) {
        let Ok(text) = std::fs::read_to_string(root.join(&entry.path)) else {
            continue;
        };
        for (at, clause) in clauses(&text) {
            out.extend(clause_pins(&entry.path, &text, at, clause, target));
        }
    }
    out
}

// frob:ticket 01MA76D9J4Q0P1D1T10CXFQRVP
/// Row 12: markdown links, `frob:doc` targets and citations of a moved `.md` page, found with the same rewriter `frob doc remap` uses.
pub fn doc_link_pins(root: &Path, files: &[FileEntry], target: &Target) -> Vec<Pin> {
    if target.is_symref || target.is_dir || !has_ext(&target.path, "md") {
        return Vec::new();
    }
    let probe = format!(
        "[moved]\n\"{}\" = \"{}.moved.md\"\n",
        target.path,
        target.path.trim_end_matches(".md")
    );
    let Ok(map) = frob_doc::MovedMap::parse(&probe) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in files
        .iter()
        .filter(|f| frob_doc::in_scope(&f.path) && f.path != target.path)
    {
        let Ok(old) = std::fs::read_to_string(root.join(&entry.path)) else {
            continue;
        };
        let Ok(Some(new)) = frob_doc::remap_text(&entry.path, &old, &map) else {
            continue;
        };
        for (n, (a, b)) in old.lines().zip(new.lines()).enumerate() {
            if a != b {
                out.push(
                    Pin::new(12, "doc-link", &entry.path, a.trim(), REWRITE, "add a row to docs/MOVED.toml for the old page, then `frob doc remap` rewrites the link")
                        .at(u32::try_from(n + 1).unwrap_or(u32::MAX))
                        .run("frob doc remap --dry-run"),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/frob/src/refactor_text.rs::quoted
    #[test]
    fn quoted_yields_the_strings_between_quotes() {
        let all: Vec<&str> = quoted(r#"accept X at "a/b.rs::f" because="why";"#).collect();
        assert_eq!(all, ["a/b.rs::f", "why"]);
    }

    // frob:tests crates/frob/src/refactor_text.rs::clauses
    #[test]
    fn clauses_split_at_semicolons_and_braces_but_not_inside_quotes() {
        let all: Vec<&str> = clauses("node n {\n  owns \"a;b\"; // x;\n  may e;\n}")
            .into_iter()
            .map(|(_, c)| c.trim())
            .collect();
        assert_eq!(all, ["node n", "owns \"a;b\"", "", "may e", "", ""]);
    }

    fn walked(dir: &Path) -> Vec<FileEntry> {
        gob_walk::walk(dir, &gob_walk::WalkConfig::default())
            .expect("walk")
            .files
    }

    // frob:tests crates/frob/src/refactor_text.rs::grmb_pins
    #[test]
    fn a_grmb_owns_glob_and_a_grant_naming_the_target_are_pinned_manual() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(
            dir.path().join("n.grmb"),
            "node n {\n  owns \"src/**\";\n  may e \"src/a.rs\";\n}\n",
        )
        .expect("write");
        let t = Target::parse("src/a.rs", dir.path()).expect("target");
        let pins = grmb_pins(dir.path(), &walked(dir.path()), &t);
        let kinds: Vec<(&str, &str, Option<u32>)> = pins
            .iter()
            .map(|p| (p.kind.as_str(), p.effect.as_str(), p.line))
            .collect();
        assert_eq!(
            kinds,
            [("owns", MANUAL, Some(2)), ("grant", MANUAL, Some(3))]
        );
        let other = Target::parse("lib/z.rs", dir.path()).expect("target");
        assert!(grmb_pins(dir.path(), &walked(dir.path()), &other).is_empty());
    }

    // frob:tests crates/frob/src/refactor_text.rs::doc_link_pins
    #[test]
    fn a_markdown_link_to_a_moved_page_is_a_rewrite_pin_and_other_targets_have_none() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("docs")).expect("mkdir");
        std::fs::write(dir.path().join("docs/a.md"), "# A\n").expect("write");
        std::fs::write(dir.path().join("docs/b.md"), "# B\n\nSee [a](a.md).\n").expect("write");
        let files = walked(dir.path());
        let t = Target::parse("docs/a.md", dir.path()).expect("target");
        let pins = doc_link_pins(dir.path(), &files, &t);
        assert_eq!(pins.len(), 1);
        assert_eq!(
            (pins[0].file.as_str(), pins[0].effect.as_str(), pins[0].line),
            ("docs/b.md", REWRITE, Some(3))
        );
        let code = Target::parse("src/a.rs", dir.path()).expect("target");
        assert!(doc_link_pins(dir.path(), &files, &code).is_empty());
    }

    /// A temp git repository with a default ledger over it.
    fn temp_ledger() -> (tempfile::TempDir, Ledger) {
        let dir = tempfile::tempdir().expect("tempdir");
        gob_git::Repo::init(dir.path()).expect("git init");
        std::fs::write(
            dir.path().join(".git/config"),
            "[core]\n\trepositoryformatversion = 0\n[user]\n\tname = Test\n\temail = test@example.com\n",
        )
        .expect("config");
        std::fs::write(dir.path().join(".git/HEAD"), "ref: refs/heads/main\n").expect("head");
        let repo = gob_git::Repo::discover(dir.path()).expect("discover");
        let ledger = Ledger::open(
            repo,
            frob_ledger::LedgerConfig::default(),
            std::sync::Arc::new(gob_time::SystemClock),
        );
        (dir, ledger)
    }

    // frob:ticket 01MB72PN09T5CBW3687M48MYX4
    // frob:tests crates/frob/src/refactor_text.rs::scope_pins
    #[test]
    fn an_open_ticket_whose_scope_covers_the_target_is_pinned_and_others_are_not() {
        use frob_ledger::model::TicketType;
        use frob_ledger::ops::NewTicket;
        let (dir, ledger) = temp_ledger();
        let mut covering = NewTicket::new("Covers", TicketType::Task);
        covering.scope = vec!["src/**".to_owned()];
        let covering = ledger.new_ticket(covering).expect("ticket");
        let mut elsewhere = NewTicket::new("Elsewhere", TicketType::Task);
        elsewhere.scope = vec!["docs/**".to_owned()];
        ledger.new_ticket(elsewhere).expect("ticket");
        let mut done = NewTicket::new("Finished", TicketType::Task);
        done.scope = vec!["src/a.rs".to_owned()];
        let done = ledger.new_ticket(done).expect("ticket");
        ledger
            .close(
                done.ticket.front.id,
                Some(frob_ledger::model::Outcome::Done),
                None,
                &[],
            )
            .expect("close");

        let t = Target::parse("src/a.rs", dir.path()).expect("target");
        let pins = scope_pins(&ledger, &t).expect("pins");
        assert_eq!(pins.len(), 1, "{pins:?}");
        assert_eq!(pins[0].kind.as_str(), "ticket-scope");
        assert_eq!(pins[0].effect.as_str(), REWRITE);
        assert!(pins[0].key.contains("src/**"), "{:?}", pins[0]);
        assert!(pins[0].key.contains(&covering.handle), "{:?}", pins[0]);

        let sym = Target::parse("src/a.rs::f", dir.path()).expect("target");
        assert!(scope_pins(&ledger, &sym).expect("pins").is_empty());
    }
}
