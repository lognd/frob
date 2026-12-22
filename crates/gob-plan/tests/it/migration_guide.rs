//! The v1 to v2 migration guide (GRL v2 S17): every `grl` block of the guide parses, checks and passes its examples,
//! and each `pair=` of a v1 block and a v2 block holds the same rule id and the same examples.

// frob:ticket 01MADZH77RHZE02XRVRXHP31H9

use gob_plan::check::{Code, Severity, check_file};
use gob_plan::examples::run_example;
use gob_plan::grl::ast::File;
use gob_plan::grl::parse;
use gob_text::FileInterner;

const GUIDE: &str = include_str!("../../../../docs/design/shared/grl-v2/08-migration.md");

/// One fenced `grl` block: its tag (`v1` or `v2`), its `pair` and its text.
struct Block {
    tag: String,
    pair: String,
    text: String,
}

// frob:ticket 01MADZH77RHZE02XRVRXHP31H9
fn blocks() -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let mut open: Option<(String, String, String)> = None;
    for line in GUIDE.lines() {
        if let Some((_, _, text)) = open.as_mut() {
            if line.starts_with("```") {
                let (tag, pair, text) = open.take().expect("open");
                out.push(Block { tag, pair, text });
            } else {
                text.push_str(line);
                text.push('\n');
            }
        } else if let Some(info) = line.strip_prefix("```grl ") {
            let mut words = info.split_whitespace();
            let tag = words.next().unwrap_or("").to_owned();
            let pair = words
                .find_map(|w| w.strip_prefix("pair="))
                .unwrap_or("")
                .to_owned();
            open = Some((tag, pair, String::new()));
        }
    }
    out
}

// frob:ticket 01MADZH77RHZE02XRVRXHP31H9
fn parsed(text: &str) -> File {
    let p = parse(FileInterner::new().intern("guide.grl"), text);
    assert!(p.is_ok(), "{:?}\n{text}", p.errors);
    p.file
}

// frob:ticket 01MADZH77RHZE02XRVRXHP31H9
#[test]
fn the_guide_has_paired_v1_and_v2_blocks() {
    let all = blocks();
    assert!(all.len() >= 4, "{} blocks", all.len());
    for b in &all {
        assert!(b.tag == "v1" || b.tag == "v2", "tag {}", b.tag);
        assert!(!b.pair.is_empty(), "a block has no pair=");
        let partners = all
            .iter()
            .filter(|o| o.pair == b.pair && o.tag != b.tag)
            .count();
        assert_eq!(partners, 1, "pair {} {}", b.pair, b.tag);
    }
}

// frob:ticket 01MADZH77RHZE02XRVRXHP31H9
#[test]
fn every_guide_rule_checks_clean_and_passes_its_examples() {
    for b in blocks() {
        let file = parsed(&b.text);
        let errors: Vec<_> = check_file(&file)
            .into_iter()
            .filter(|d| d.severity == Severity::Error)
            .collect();
        assert!(errors.is_empty(), "{} {}: {errors:?}", b.tag, b.pair);
        for rule in &file.rules {
            for ex in &rule.examples {
                let r = run_example(rule, ex).expect("example runs");
                assert!(r.passed, "{} {}: {r:?}", b.tag, b.pair);
            }
        }
    }
}

// frob:ticket 01MADZH77RHZE02XRVRXHP31H9
#[test]
fn a_pair_keeps_the_rule_id_and_the_example_count() {
    let all = blocks();
    for v1 in all.iter().filter(|b| b.tag == "v1") {
        let v2 = all
            .iter()
            .find(|b| b.tag == "v2" && b.pair == v1.pair)
            .expect("partner");
        let (a, b) = (parsed(&v1.text), parsed(&v2.text));
        assert_eq!(a.rules[0].id.text, b.rules[0].id.text);
        assert_eq!(a.rules[0].examples.len(), b.rules[0].examples.len());
    }
}

// frob:ticket 01MADZH77RHZE02XRVRXHP31H9
#[test]
fn the_unanchored_form_the_guide_warns_about_is_grl021() {
    let anchor = blocks()
        .into_iter()
        .find(|b| b.tag == "v2" && b.pair == "anchor")
        .expect("anchor block");
    let bare = anchor
        .text
        .replace(" where c inside f and c.callee == \"log\"", "");
    assert_ne!(bare, anchor.text);
    let codes: Vec<_> = check_file(&parsed(&bare))
        .iter()
        .filter_map(|d| d.code)
        .collect();
    assert!(codes.contains(&Code::Grl021), "{codes:?}");
}
