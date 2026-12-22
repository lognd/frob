//! Drift check: every reserved word of the real keyword table is defined in LANGUAGE.md 3.1.
// frob:ticket 01M9X5TBWHBR8991E27444GXNY

use grimble_model::keywords::{KEYWORDS, PLANNING_ITEM_WORDS};

/// Backticked words in the first column of the LANGUAGE.md 3.1 table.
fn section_words(doc: &str) -> Vec<String> {
    let start = doc.find("### 3.1 Reserved words").expect("3.1 heading");
    let rest = &doc[start..];
    let end = rest[4..].find("\n### ").map_or(rest.len(), |i| i + 4);
    let mut words = Vec::new();
    for line in rest[..end].lines().filter(|l| l.starts_with("| `")) {
        let cell = line.trim_start_matches('|').split('|').next().unwrap_or("");
        words.extend(cell.split('`').skip(1).step_by(2).map(str::to_owned));
    }
    words
}

#[test]
fn language_md_lists_every_reserved_word() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/design/grimble/LANGUAGE.md"
    );
    let doc = std::fs::read_to_string(path).expect("LANGUAGE.md");
    let listed = section_words(&doc);
    let missing: Vec<&&str> = KEYWORDS
        .iter()
        .filter(|w| !PLANNING_ITEM_WORDS.contains(w) && !listed.iter().any(|l| l == *w))
        .collect();
    assert!(
        missing.is_empty(),
        "LANGUAGE.md 3.1 lacks reserved words from keywords.rs: {missing:?}"
    );
}

// frob:ticket 01M9YM5ZX7YX3RFKX71X7S8A17
// frob:tests crates/grimble-model/src/keywords.rs::renamed_word
#[test]
fn every_refused_old_word_is_shown_as_not_a_keyword() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/design/grimble/LANGUAGE.md"
    );
    let doc = std::fs::read_to_string(path).expect("LANGUAGE.md");
    for word in [
        "ambient", "escalate", "excuse", "excuses", "attests", "defer", "hotfix",
    ] {
        let new = grimble_model::keywords::renamed_word(word).expect("refused word");
        let row = doc
            .lines()
            .find(|l| l.starts_with(&format!("| `{word}` |")) && l.contains("not a keyword"))
            .unwrap_or_else(|| panic!("LANGUAGE.md has no `not a keyword` row for `{word}`"));
        assert!(
            row.contains(&format!("`{new}`")),
            "row for `{word}` omits `{new}`"
        );
    }
}

// frob:ticket 01MAEZ68SR66R01EFW0MKPGQP2
// frob:tests crates/grimble-model/src/keywords.rs::CONTEXTUAL_WORDS
#[test]
fn every_contextual_word_is_matched_by_spelling_in_the_parser_sources() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut text = String::new();
    let mut dirs = vec![src];
    while let Some(dir) = dirs.pop() {
        for e in std::fs::read_dir(dir).expect("src").flatten() {
            let p = e.path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && !p.ends_with("keywords.rs")
            {
                text.push_str(&std::fs::read_to_string(&p).expect("read"));
            }
        }
    }
    for w in grimble_model::keywords::CONTEXTUAL_WORDS {
        assert!(
            text.contains(&format!("\"{w}\"")),
            "`{w}` is listed as contextual but no source matches it by spelling"
        );
        assert!(
            !grimble_model::keywords::is_keyword(w),
            "`{w}` is contextual, so it must not be reserved"
        );
    }
}
