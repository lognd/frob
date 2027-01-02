//! The behaviours of the load-time error renderer (comptime.md 6.3, R4, R6; slice CT0).

// frob:ticket 01MBAGMJFXEEH3M4B271Y49SF0

use grimble_model::load_time::{CODES, Label, LoadTimeError, slug_of};

fn err() -> LoadTimeError {
    LoadTimeError::new("DECL003", "a.grmb", (4, 16), "a statement").expect("listed")
}

fn eval_with_frames(n: usize) -> LoadTimeError {
    let mut e = LoadTimeError::new("EVAL002", "a.grmb", (1, 1), "boom").expect("listed");
    for i in 0..n {
        let label = if i == 0 { Label::In } else { Label::Via };
        e = e.with(label, &format!("fn f{i}"));
    }
    e
}

#[test]
fn every_code_of_the_doc_table_is_registered_with_its_slug() {
    let doc = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/design/grimble/comptime.md"
    ))
    .expect("comptime.md");
    let rows: Vec<(String, String)> = doc
        .lines()
        .filter(|l| l.starts_with("| DECL0") || l.starts_with("| EVAL0"))
        .filter_map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            (cells.len() > 2).then(|| (cells[1].to_owned(), cells[2].trim_matches('`').to_owned()))
        })
        .collect();
    let registry: Vec<(String, String)> = CODES
        .iter()
        .map(|(c, s)| ((*c).to_owned(), (*s).to_owned()))
        .collect();
    assert_eq!(rows, registry);
    assert_eq!(slug_of("EVAL001"), Some("budget"));
    assert_eq!(slug_of("TYPE001"), None);
}

#[test]
fn an_unlisted_code_is_refused_and_the_nearest_is_named() {
    let e = LoadTimeError::new("DECL03", "a", (1, 1), "s").expect_err("unlisted");
    assert_eq!(e.closest, "DECL003");
    assert!(e.to_string().contains("`DECL03`") && e.to_string().contains("`DECL003`"));
    assert!(LoadTimeError::new("TYPE001", "a", (1, 1), "s").is_err());
}

#[test]
fn labels_print_in_canonical_order_whatever_the_insertion_order() {
    let text = err()
        .with(Label::Fix, "f")
        .with(Label::Why, "w")
        .with(Label::Wants, "x")
        .render(false);
    let words: Vec<&str> = text
        .lines()
        .skip(1)
        .map(|l| l.trim().split(' ').next().unwrap_or(""))
        .collect();
    assert_eq!(words, ["wants", "why", "fix", "see"]);
}

#[test]
fn the_label_is_padded_to_eight_columns_and_see_ends_every_message() {
    let text = err()
        .with(Label::Closest, "`layer`")
        .with(Label::Got, "3")
        .render(false);
    let want = "DECL003 error a.grmb:4:16: a statement\n  got     3\n  closest `layer`\n  see     frob explain DECL003";
    assert_eq!(text, want);
}

#[test]
fn a_wrong_space_in_the_expected_text_fails() {
    let text = err().with(Label::Got, "3").render(false);
    assert_ne!(text, text.replace("  got     3", "  got    3"));
}

#[test]
fn a_multi_line_text_continues_under_the_text_column() {
    let text = err().with(Label::Fix, "one\ntwo").render(false);
    assert!(text.contains("  fix     one\n          two\n"), "{text}");
}

#[test]
fn quoting_trims_the_indent_and_aims_the_caret() {
    let src = "a\n    attr layer = \"3\";\n";
    let text = err().quoting(Label::Here, src, 2, (18, 3)).render(false);
    let want = "  here    attr layer = \"3\";\n                       ^^^\n";
    assert!(text.contains(want), "{text}");
}

#[test]
fn quoting_a_line_the_source_lacks_adds_nothing() {
    let text = err()
        .quoting(Label::Here, "one line", 9, (1, 1))
        .render(false);
    assert!(!text.contains("here"), "{text}");
}

#[test]
fn a_zero_length_span_prints_no_caret_line() {
    let text = err().quoting(Label::Here, "abc", 1, (2, 0)).render(false);
    assert!(text.contains("  here    abc\n  see"), "{text}");
}

#[test]
fn a_chain_of_three_frames_is_shown_whole() {
    let text = eval_with_frames(3).render(false);
    assert!(
        text.contains("  in      fn f0\n  via     fn f1\n  via     fn f2\n"),
        "{text}"
    );
}

#[test]
fn a_longer_chain_shows_the_innermost_a_fold_and_the_outermost() {
    let text = eval_with_frames(7).render(false);
    let want =
        "  in      fn f0\n  via     (5 frames between; --verbose shows all)\n  via     fn f6\n";
    assert!(text.contains(want), "{text}");
    assert!(!text.contains("fn f3"));
}

#[test]
fn verbose_shows_every_frame() {
    let text = eval_with_frames(7).render(true);
    assert_eq!(text.matches("fn f").count(), 7, "{text}");
    assert!(!text.contains("--verbose"));
}

#[test]
fn repeated_frames_fold_with_a_count_before_the_limit_applies() {
    let e = LoadTimeError::new("EVAL002", "a", (1, 1), "s")
        .expect("listed")
        .with(Label::In, "fn a")
        .with(Label::Via, "fn b")
        .with(Label::Via, "fn b")
        .with(Label::Via, "fn b")
        .with(Label::Via, "fn c");
    let text = e.render(false);
    assert!(text.contains("  via     fn b (x 3)\n"), "{text}");
    assert!(!text.contains("--verbose"), "3 distinct frames fit: {text}");
}

#[test]
fn blocked_items_are_listed_once_sorted() {
    let text = err()
        .with(Label::Blocks, "claim b")
        .with(Label::Blocks, "claim a")
        .with(Label::Blocks, "claim b")
        .render(false);
    assert!(
        text.contains("  blocks  claim a\n  blocks  claim b\n  see"),
        "{text}"
    );
}

#[test]
fn more_than_five_blocked_items_fold_into_a_count() {
    let mut e = err();
    for c in ["a", "b", "c", "d", "e", "f", "g"] {
        e = e.with(Label::Blocks, &format!("claim {c}"));
    }
    let text = e.render(false);
    assert!(
        text.contains("  blocks  claim e\n  blocks  ... and 2 more (7 in all; --json lists all)\n"),
        "{text}"
    );
    assert!(!text.contains("claim f"));
    let json = e.to_json();
    assert_eq!(json["blocks"].as_array().map(Vec::len), Some(7));
}

#[test]
fn json_carries_the_fixed_fields_labels_and_every_frame() {
    let e = eval_with_frames(7)
        .with(Label::Fix, "one")
        .with(Label::Fix, "two")
        .with(Label::Why, "because");
    let j = e.to_json();
    assert_eq!(j["code"], "EVAL002");
    assert_eq!(j["severity"], "error");
    assert_eq!(
        (j["file"].as_str(), j["line"].as_u64(), j["column"].as_u64()),
        (Some("a.grmb"), Some(1), Some(1))
    );
    assert_eq!(j["anchor"], "a.grmb:1:1");
    assert_eq!(j["message"], "boom");
    assert_eq!(j["why"], "because");
    assert_eq!(j["fix"], serde_json::json!(["one", "two"]));
    assert_eq!(j["frames"].as_array().map(Vec::len), Some(7));
    assert_eq!(j["see"], "frob explain EVAL002");
}
