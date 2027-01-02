//! `explain WORD`: the page of one grimble or GRL word (group, kind, status, where it is documented,
//! its neighbours), read from the generated vocabulary registry embedded in the binary
//! (`docs/reference/vocabulary.md`), so the terminal, the web page and the drift tests share one source.

// frob:ticket 01MAEZ6AQG13BEXVSP0YMH3XW7
// frob:ticket 01MAFZ4E1R8GHF1WN3K9WVJV9T
// frob:ticket 01MB97MFT6E1XYDH2TDV4JNB26

/// The generated vocabulary cheat sheet, embedded at build time.
const VOCABULARY: &str = include_str!("../embedded/docs/reference/vocabulary.md");

/// The most neighbours a page lists before `and N more`.
const NEIGHBOURS: usize = 12;

/// One row of the cheat sheet.
#[derive(Debug, Clone, Copy)]
pub struct Word {
    /// The word as written in a model or rule.
    pub word: &'static str,
    /// The concept group the word is listed under.
    pub group: &'static str,
    /// Keyword, relation, property or atom.
    pub kind: &'static str,
    /// Adopted, removed or planned.
    pub status: &'static str,
    /// The crate whose table defines the word.
    pub owner: &'static str,
    /// The repo-relative doc and anchor, empty when none.
    pub doc: &'static str,
}

/// Every row of the embedded cheat sheet.
// frob:ticket 01MAEZ6AQG13BEXVSP0YMH3XW7
pub fn words() -> Vec<Word> {
    let mut group = "";
    let mut out = Vec::new();
    for line in VOCABULARY.lines() {
        if let Some(g) = line.strip_prefix("## ") {
            group = g.trim();
            continue;
        }
        let cells: Vec<&'static str> = line.split('|').map(str::trim).collect();
        // `| word | kind | status | owner | doc |` splits into an empty first and last cell.
        let [_, word, kind, status, owner, doc, _] = cells[..] else {
            continue;
        };
        let Some(word) = word.strip_prefix('`').and_then(|w| w.strip_suffix('`')) else {
            continue;
        };
        out.push(Word {
            word,
            group,
            kind,
            status,
            owner,
            doc: doc_path(doc),
        });
    }
    out
}

/// The repo-relative target of a `[name](../path#anchor)` cell, empty for `-`.
fn doc_path(cell: &'static str) -> &'static str {
    let Some(target) = cell
        .split_once("](")
        .and_then(|(_, rest)| rest.strip_suffix(')'))
    else {
        return "";
    };
    target.strip_prefix("../").unwrap_or(target)
}

/// The ids to offer as near misses for an unknown word.
pub fn ids() -> Vec<&'static str> {
    words().into_iter().map(|w| w.word).collect()
}

/// The page of `word` (matched as written, else ignoring case), or `None`. A word that is both a
/// grimble and a GRL word (`node`) gets one section per row.
// frob:ticket 01MAEZ6AQG13BEXVSP0YMH3XW7
pub fn page(word: &str) -> Option<(&'static str, String)> {
    let all = words();
    let wanted = word.trim();
    let mut found: Vec<&Word> = all.iter().filter(|w| w.word == wanted).collect();
    if found.is_empty() {
        found = all
            .iter()
            .filter(|w| w.word.eq_ignore_ascii_case(wanted))
            .collect();
    }
    let first = found.first()?;
    let mut out = String::new();
    for w in &found {
        out.push_str(&section(w, &all));
    }
    out.push_str(
        "\nAll words: docs/reference/vocabulary.md; `grimble rule word list` lists the GRL words.\n",
    );
    Some((first.word, out))
}

/// A before and after example of a removed form whose fix is more than a respelling.
// frob:ticket 01MB97MFT6E1XYDH2TDV4JNB26
fn removed_example(word: &str) -> Option<&'static str> {
    match word {
        "namespace" => Some(
            "Before (refused, MDL000):\n\n```\nnamespace api {\n  node gateway : trusted { clearance Secret; }\n}\n```\n\nAfter:\n\n```\nsystem api {\n  node gateway : trusted { clearance Secret; }\n}\n```\n\nThe word `namespace` is free as a name.\n",
        ),
        "when" => Some(
            "Before (refused, MDL000):\n\n```\nboundary b1 endorse f : foreign -> trusted when \"checked\";\n```\n\nAfter:\n\n```\n/// Endorsed once the payload is checked.\nboundary b1 endorse f : foreign -> trusted;\n```\n\nThe word `when` is free as a name.\n",
        ),
        _ => None,
    }
}

// frob:ticket 01MB9DQ8EEW8S9FEGP1E8R2HQ9
/// The grammar, meaning and a worked example of an adopted contextual word whose page needs more than its row.
fn adopted_example(word: &str) -> Option<&'static str> {
    match word {
        "where" => Some(
            "A layer fence is one claim over every pair of nodes that implement an interface:\n\n```\ninterface crate_node { attr layer: int; }\nnode io  : trusted { clearance Internal; implements crate_node; attr layer = 1; }\nnode cli : trusted { clearance Internal; implements crate_node; attr layer = 2; }\n\nclaim crate_fence { never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B; }\n```\n\nGrammar: `never A: I depends on B: J where attr K of A CMP attr K of B;` (or `flows to`), with `CMP` one of `<`, `<=`, `=`, `!=`. `A` and `B` are variables (one capital letter) bound to interfaces, one key, one comparison; `>` and `>=` are refused (swap the operands).\n\nMeaning: the claim lowers to one `never X depends on Y` member per ordered pair of distinct nodes that both carry `attr K` and satisfy the comparison, named `crate_fence[X, Y]`. The pairs range over the implementers of `I` and `J`. `<=` forbids same-layer dependencies; `<` allows them. Members depend on the attributes only, never on the flows, and are decided transitively like any `never ... depends on`. A node that implements the interface but sets no `attr K` is an undecided member (CLAIM003), never dropped.\n\nErrors: DECL015 `variable-unbound` (a variable with no interface, or an interface that does not declare the key; its fix line is the rewritten claim), MDL009 `where-shape`, `where-not-number`, `where-vacuous` (no member), `where-test-node`; CLAIM003 `attr-undecided` for a non-number under `<` or `<=`.\n\nNext: `grimble explain claim NAME` prints the members, the derived ranks, the folds and the approval; `grimble explain layers` prints the ranks to start from; `grimble explain MDL009` lists the rule; the design is docs/design/grimble/claim-compaction.md.\n",
        ),
        _ => None,
    }
}

/// The section of one row: its facts, what to write instead, and its neighbours.
// frob:ticket 01MA3PAPGRH6EQNK7BRRW6N5KR
fn section(found: &Word, all: &[Word]) -> String {
    let mut out = format!(
        "# `{}`: {} {}\n\n- Group: {}\n- Kind: {}\n- Status: {}\n- Defined in: `{}`\n",
        found.word, found.status, found.kind, found.group, found.kind, found.status, found.owner
    );
    if found.doc.is_empty() {
        out.push_str("- Documented in: not yet\n");
    } else {
        out.push_str("- Documented in: docs/");
        out.push_str(found.doc);
        out.push('\n');
    }
    if let Some(text) = grimble_model::keywords::renamed_text(found.word) {
        out.push_str("\n## What to write instead\n\n");
        out.push_str(&text);
        out.push('\n');
        if let Some(example) = removed_example(found.word) {
            out.push_str("\n## Example\n\n");
            out.push_str(example);
        }
    } else if let Some(example) = adopted_example(found.word) {
        out.push_str("\n## Grammar and example\n\n");
        out.push_str(example);
    } else if found.status == "planned" {
        out.push_str(
            "\n## What to do\n\nThe word is designed but not built; do not write it yet.\n",
        );
    }
    let near: Vec<&Word> = all
        .iter()
        .filter(|w| w.group == found.group && w.word != found.word)
        .collect();
    if !near.is_empty() {
        out.push_str("\n## Neighbours\n\nOther words of the same group:\n\n");
        for w in near.iter().take(NEIGHBOURS) {
            out.extend(["- `", w.word, "` (", w.kind, ", ", w.status, ")\n"]);
        }
        if near.len() > NEIGHBOURS {
            out.extend(["- and ", &(near.len() - NEIGHBOURS).to_string(), " more\n"]);
        }
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:tests crates/grimble/src/vocab_page.rs::words
    #[test]
    fn the_embedded_sheet_parses_into_grouped_rows() {
        let all = words();
        assert!(all.len() > 100, "{} rows", all.len());
        let word = all.iter().find(|w| w.word == "exempt").expect("exempt row");
        assert_eq!(word.status, "adopted");
        assert!(
            word.doc.starts_with("design/grimble/LANGUAGE.md#"),
            "{}",
            word.doc
        );
        assert!(!word.group.is_empty());
    }

    // frob:tests crates/grimble/src/vocab_page.rs::ids
    #[test]
    fn ids_lists_every_row_word_in_sheet_order() {
        let listed = ids();
        let rows = words();
        assert_eq!(listed.len(), rows.len());
        assert!(listed.iter().zip(&rows).all(|(id, w)| *id == w.word));
        assert!(listed.contains(&"exempt"));
    }

    // frob:tests crates/grimble/src/vocab_page.rs::page
    #[test]
    fn a_removed_word_page_says_what_to_write() {
        let (_, text) = page("ambient").expect("ambient is a refused word");
        assert!(text.contains("Status: removed"), "{text}");
        assert!(text.contains("on_fault"), "{text}");
        assert!(page("no-such-word").is_none());
    }

    // frob:tests crates/grimble/src/vocab_page.rs::adopted_example
    #[test]
    fn the_where_page_shows_the_grammar_and_an_example() {
        let (_, text) = page("where").expect("where is an adopted word");
        assert!(text.contains("Status: adopted"), "{text}");
        assert!(text.contains("## Grammar and example"), "{text}");
        assert!(
            text.contains("never A: crate_node depends on B: crate_node where attr layer of A <= attr layer of B;"),
            "{text}"
        );
        assert!(text.contains("crate_fence[X, Y]"), "{text}");
    }

    // frob:tests crates/grimble/src/vocab_page.rs::removed_example
    #[test]
    fn namespace_and_when_pages_show_what_to_write_and_an_example() {
        for (word, fix) in [("namespace", "system"), ("when", "///")] {
            let (_, text) = page(word).expect("removed word has a page");
            assert!(text.contains("Status: removed"), "{text}");
            assert!(text.contains("## What to write instead"), "{text}");
            assert!(text.contains("## Example"), "{text}");
            assert!(text.contains(fix), "{text}");
        }
    }
}
