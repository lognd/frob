//! The vocabulary registry: one row per grimble or GRL word, filled by reflection from the tables
//! the parser and the GRL engine already use, and the drift checks that keep the docs and the
//! fixtures honest about it (`docs/reference/vocabulary.md`).
//!
//! First slice: grimble keywords and planning words (`grimble_model::keywords`), refused old
//! spellings (the `not a keyword` rows of LANGUAGE.md that `renamed_message` still refuses), and
//! the GRL catalog (kinds, fields, verbs, flags, functions, side relations). Rule ids, reasons,
//! units, channels and the symbol tables are follow-up tickets.

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2

use std::collections::BTreeMap;
use std::path::Path;

use grimble_check::keywords::{
    CONTEXTUAL_WORDS, KEYWORDS, PLANNING_BODY_WORDS, PLANNING_ITEM_WORDS, renamed_message,
};

/// Repo-relative page that documents the grimble words.
pub const LANGUAGE_DOC: &str = "docs/design/grimble/LANGUAGE.md";
/// Repo-relative page that documents the GRL words.
pub const GRL_DOC: &str = "docs/reference/grl/catalog.md";

/// What sort of word a row is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A grimble reserved or planning word.
    Keyword,
    /// A GRL field or flag.
    Property,
    /// A GRL verb or side relation.
    Relation,
    /// A rule id (follow-up).
    Rule,
    /// A reason word (follow-up).
    Reason,
    /// A GRL kind or built-in function.
    GrlAtom,
}

impl Kind {
    /// The word as shown in the cheat sheet.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Keyword => "keyword",
            Self::Property => "property",
            Self::Relation => "relation",
            Self::Rule => "rule",
            Self::Reason => "reason",
            Self::GrlAtom => "grl_atom",
        }
    }
}

/// Whether the word is live, refused, or only designed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// Built and read.
    Adopted,
    /// Documented but not built yet.
    Planned,
    /// Refused with a message naming its replacement.
    Removed,
}

impl Status {
    /// The word as shown in the cheat sheet.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Adopted => "adopted",
            Self::Planned => "planned",
            Self::Removed => "removed",
        }
    }
}

/// One word of the vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The word as written.
    pub word: String,
    /// The concept it belongs to.
    pub concept_group: String,
    /// What sort of word it is.
    pub kind: Kind,
    /// Whether it is built.
    pub status: Status,
    /// The crate that defines it (`-` for a planned word).
    pub owner_crate: &'static str,
    /// Repo-relative document path with an optional `#anchor`; empty when no doc row exists.
    pub doc_anchor: String,
}

/// One word row of a hand-written doc table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocRow {
    /// The word.
    pub word: String,
    /// The status cell, lowercased.
    pub status: String,
    /// The anchor of the section holding the row.
    pub anchor: String,
}

/// The GitHub-style anchor of a heading.
pub fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// The word rows of the `| Word |` tables under the `3.x` headings of `doc` (LANGUAGE.md section 3):
/// backticked words of the first column with the status cell.
// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
pub fn doc_rows(doc: &str, path: &str) -> Vec<DocRow> {
    let mut anchor = String::new();
    let mut in_section = false;
    let mut in_table = false;
    let mut rows = Vec::new();
    for line in doc.lines() {
        if let Some(h) = line
            .strip_prefix("### ")
            .or_else(|| line.strip_prefix("## "))
        {
            anchor = format!("{path}#{}", slug(h));
            in_section = h.trim_start().starts_with("3.");
            in_table = false;
        } else if line.starts_with("| Word |") {
            in_table = in_section;
        } else if !line.starts_with('|') {
            // a blank or prose line ends the table, so a later table (near misses) is not read
            in_table = false;
        } else if in_table && line.starts_with("| `") {
            let mut cells = line.trim_start_matches('|').split('|');
            let first = cells.next().unwrap_or("");
            let status = cells.nth(1).unwrap_or("").trim().to_lowercase();
            for word in first.split('`').skip(1).step_by(2) {
                rows.push(DocRow {
                    word: word.to_owned(),
                    status: status.clone(),
                    anchor: anchor.clone(),
                });
            }
        }
    }
    rows
}

/// True when a doc status cell says the word is refused.
fn doc_says_removed(status: &str) -> bool {
    status.starts_with("not a keyword") || status.starts_with("removed")
}

/// True when a doc status cell says the word is designed but not built (`open` is an undecided design).
fn is_planned(status: &str) -> bool {
    status.starts_with("planned") || status.starts_with("open")
}

/// The concept a grimble word belongs to.
// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
fn keyword_group(word: &str) -> &'static str {
    const GROUPS: &[(&str, &[&str])] = &[
        (
            "structure and identity",
            &[
                "module",
                "part",
                "of",
                "as",
                "alias",
                "renamed_from",
                "attr",
                "for",
                "on",
                "include",
                "use",
                "pack",
                "version",
                "digest",
                "template",
                "extend",
            ],
        ),
        (
            "nodes and trust",
            &[
                "node",
                "kind",
                "owns",
                "clearance",
                "boundary",
                "endorse",
                "declassify",
                "surface",
            ],
        ),
        (
            "capabilities and debt",
            &[
                "may", "at", "via", "offers", "policy", "never", "accept", "exempt", "assumed",
            ],
        ),
        (
            "flows and data",
            &[
                "flow",
                "rate",
                "age",
                "size",
                "latency",
                "transport",
                "contract",
                "shape",
                "versioning",
                "double",
            ],
        ),
        (
            "claims and evidence",
            &[
                "claim",
                "bound",
                "evidence",
                "tests",
                "ref",
                "satisfies",
                "decides",
                "artifact",
                "decision",
                "supersedes",
            ],
        ),
        (
            "planning heads",
            &[
                "system", "actor", "goal", "step", "scenario", "impl", "page",
            ],
        ),
    ];
    // A plain loop: a `.find(..)` call is matched by name to unrelated `find` methods the
    // capability pass cannot type, which reads as a clock use over an unresolved edge.
    for (group, words) in GROUPS {
        if words.contains(&word) {
            return group;
        }
    }
    "planning bodies"
}

/// The grimble rows: code words from the keyword tables, refused words from the doc rows.
fn grimble_rows(docs: &[DocRow]) -> Vec<Row> {
    let anchor_of = |w: &str| {
        docs.iter()
            .find(|d| d.word == w)
            .map(|d| d.anchor.clone())
            .unwrap_or_default()
    };
    let mut rows = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for words in [KEYWORDS, PLANNING_ITEM_WORDS, PLANNING_BODY_WORDS] {
        for w in words {
            if !seen.insert(*w) {
                continue;
            }
            rows.push(Row {
                word: (*w).to_owned(),
                concept_group: keyword_group(w).to_owned(),
                kind: Kind::Keyword,
                status: Status::Adopted,
                owner_crate: "grimble-model",
                doc_anchor: anchor_of(w),
            });
        }
    }
    for w in CONTEXTUAL_WORDS {
        if seen.insert(*w) {
            rows.push(Row {
                word: (*w).to_owned(),
                concept_group: "contextual words".to_owned(),
                kind: Kind::Keyword,
                status: Status::Adopted,
                owner_crate: "grimble-model",
                doc_anchor: anchor_of(w),
            });
        }
    }
    for d in docs {
        if seen.contains(d.word.as_str()) {
            continue;
        }
        if doc_says_removed(&d.status) && renamed_message(&d.word).is_some() {
            seen.insert(d.word.as_str());
            rows.push(Row {
                word: d.word.clone(),
                concept_group: "refused old spellings".to_owned(),
                kind: Kind::Keyword,
                status: Status::Removed,
                owner_crate: "grimble-model",
                doc_anchor: d.anchor.clone(),
            });
        } else if is_planned(&d.status) {
            seen.insert(d.word.as_str());
            rows.push(Row {
                word: d.word.clone(),
                concept_group: "planned".to_owned(),
                kind: Kind::Keyword,
                status: Status::Planned,
                owner_crate: "-",
                doc_anchor: d.anchor.clone(),
            });
        }
    }
    rows
}

/// The GRL rows, reflected from the `gob_plan::catalog` tables.
fn grl_rows() -> Vec<Row> {
    use gob_plan::catalog::{COMMON_FIELDS, FLAGS, FUNCTIONS, KINDS, SIDE_RELATIONS, VERBS};
    let row = |word: String, group: &str, kind: Kind| Row {
        word,
        concept_group: group.to_owned(),
        kind,
        status: Status::Adopted,
        owner_crate: "gob-plan",
        doc_anchor: GRL_DOC.to_owned(),
    };
    let mut rows = Vec::new();
    for f in COMMON_FIELDS {
        rows.push(row(
            format!(".{}", f.name),
            "grl common fields",
            Kind::Property,
        ));
    }
    for k in KINDS {
        rows.push(row(k.word.to_owned(), "grl kinds", Kind::GrlAtom));
        for f in k.fields {
            rows.push(row(
                format!("{}.{}", k.word, f.name),
                "grl kind fields",
                Kind::Property,
            ));
        }
    }
    for v in VERBS {
        rows.push(row(v.word.to_owned(), "grl verbs", Kind::Relation));
    }
    for f in FLAGS {
        rows.push(row(format!("is {}", f.word), "grl flags", Kind::Property));
    }
    for f in FUNCTIONS {
        rows.push(row(f.name.to_owned(), "grl functions", Kind::GrlAtom));
    }
    for s in SIDE_RELATIONS {
        rows.push(row(s.name.to_owned(), "grl side relations", Kind::Relation));
    }
    rows
}

/// Why the registry could not be built.
#[derive(Debug, thiserror::Error)]
pub enum VocabError {
    /// The language page could not be read.
    #[error("read {LANGUAGE_DOC}: {0}")]
    Io(#[from] std::io::Error),
}

/// Every row of the registry below `root`, sorted by group, kind and word.
///
/// # Errors
/// [`VocabError`] when LANGUAGE.md is unreadable.
pub fn rows(root: &Path) -> Result<Vec<Row>, VocabError> {
    let doc = std::fs::read_to_string(root.join(LANGUAGE_DOC))?;
    let docs = doc_rows(&doc, LANGUAGE_DOC);
    let mut rows = grimble_rows(&docs);
    rows.extend(grl_rows());
    rows.sort_by(|a, b| {
        (&a.concept_group, a.kind, &a.word).cmp(&(&b.concept_group, b.kind, &b.word))
    });
    Ok(rows)
}

/// The text a fixture search runs over: every `.grmb` and `.grl` file, the markdown test corpora and
/// tutorials, and the integration-test sources (rules and models written inline), below `root`.
// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
pub fn fixture_text(root: &Path) -> String {
    const SKIP: &[&str] = &["target", ".git", "node_modules", "embedded", "dist"];
    fn walk(dir: &Path, root: &Path, out: &mut String) {
        let Ok(entries) = gob_fs::dir_entries(dir) else {
            return;
        };
        for e in entries {
            let path = e.path();
            if path.is_dir() {
                if !path
                    .file_name()
                    .is_some_and(|n| SKIP.iter().any(|s| n == *s))
                {
                    walk(&path, root, out);
                }
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .map(gob_path::forward_slashes)
                .unwrap_or_default();
            let is_ext = |want: &str| path.extension().is_some_and(|x| x == want);
            // Markdown corpora, tutorials and the test sources that carry inline rules and models.
            let in_tests = rel.starts_with("crates/") && gob_symbols::is_test_path(&rel);
            let corpus = (is_ext("md") && (rel.starts_with("docs/tutorial/") || in_tests))
                || (is_ext("rs") && in_tests && !rel.starts_with("crates/gob-dev/"));
            if (is_ext("grmb") || is_ext("grl") || corpus)
                && let Ok(text) = std::fs::read_to_string(&path)
            {
                out.push_str(&text);
                out.push('\n');
            }
        }
    }
    let mut out = String::new();
    walk(root, root, &mut out);
    out
}

/// True when `word` occurs in `text` as a whole identifier (or, for dotted and spaced words, as a substring).
pub fn used_in(word: &str, text: &str) -> bool {
    // A field `kind.field` or `.field` is used when the field word is; a flag `is x` when `x` is.
    let needle = word
        .rsplit(['.', ' '])
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or(word);
    let needle = if word.contains('.') && !word.starts_with('.') && word.split('.').count() > 1 {
        // a side relation keeps its dotted name; a kind field is read by its field word
        if word
            .split('.')
            .next()
            .is_some_and(|root| gob_plan::catalog::SIDE_ROOTS.contains(&root))
        {
            word
        } else {
            needle
        }
    } else {
        needle
    };
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(needle).any(|(i, m)| {
        let before = text[..i].chars().next_back();
        let after = text[i + m.len()..].chars().next();
        !before.is_some_and(is_word) && !after.is_some_and(is_word)
    })
}

/// The drift findings for `rows` against the doc rows, the GRL catalog page and the fixture text.
pub fn drift(rows: &[Row], docs: &[DocRow], catalog_page: &str, fixtures: &str) -> Vec<String> {
    let mut out = Vec::new();
    for r in rows {
        let code = r.status != Status::Planned;
        let documented = if r.owner_crate == "gob-plan" {
            let needle = r.word.rsplit(['.', ' ']).next().unwrap_or(&r.word);
            catalog_page.contains(&format!("`{needle}`"))
                || catalog_page.contains(&format!("`.{needle}`"))
                || catalog_page.contains(&format!("`{}`", r.word))
                || catalog_page.contains(&format!("`{}", r.word))
        } else {
            docs.iter().any(|d| d.word == r.word)
        };
        if code && !documented {
            out.push(format!("code word `{}` has no doc row", r.word));
        }
        if r.status == Status::Adopted && !used_in(&r.word, fixtures) {
            out.push(format!(
                "defined word `{}` is used in no fixture or pack",
                r.word
            ));
        }
    }
    let by_word: BTreeMap<&str, &Row> = rows.iter().map(|r| (r.word.as_str(), r)).collect();
    for d in docs {
        if is_planned(&d.status) {
            continue;
        }
        match by_word.get(d.word.as_str()) {
            None => out.push(format!(
                "doc row `{}` ({}) has no code; mark it `planned` or delete it",
                d.word, d.status
            )),
            Some(r) if doc_says_removed(&d.status) && r.status != Status::Removed => {
                // a word documented as refused that the parser still reads is a lie in one of them
                out.push(format!(
                    "doc row `{}` says {} but the code still defines it",
                    d.word, d.status
                ));
            }
            Some(_) => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(word: &str, status: Status) -> Row {
        Row {
            word: word.to_owned(),
            concept_group: "g".to_owned(),
            kind: Kind::Keyword,
            status,
            owner_crate: "grimble-model",
            doc_anchor: String::new(),
        }
    }

    fn doc(word: &str, status: &str) -> DocRow {
        DocRow {
            word: word.to_owned(),
            status: status.to_owned(),
            anchor: String::new(),
        }
    }

    // frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
    #[test]
    fn a_code_word_with_no_doc_row_is_a_finding() {
        let f = drift(&[row("zed", Status::Adopted)], &[], "", "zed");
        assert!(f.iter().any(|m| m.contains("no doc row")), "{f:?}");
    }

    // frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
    #[test]
    fn a_doc_row_with_no_code_is_a_finding_unless_planned() {
        let f = drift(&[], &[doc("ghost", "adopted")], "", "");
        assert!(f.iter().any(|m| m.contains("no code")), "{f:?}");
        assert!(drift(&[], &[doc("ghost", "planned")], "", "").is_empty());
    }

    // frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
    #[test]
    fn a_defined_word_used_nowhere_is_a_finding() {
        let r = row("zed", Status::Adopted);
        let f = drift(
            std::slice::from_ref(&r),
            &[doc("zed", "adopted")],
            "",
            "zedx other",
        );
        assert!(f.iter().any(|m| m.contains("no fixture")), "{f:?}");
        assert!(drift(&[r], &[doc("zed", "adopted")], "", "a zed b").is_empty());
    }

    // frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
    #[test]
    fn slugs_follow_the_github_rule() {
        assert_eq!(slug("3.1 Reserved words"), "31-reserved-words");
    }
}
