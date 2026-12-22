//! No-panic properties: arbitrary token streams, arbitrary text and mutated valid rules.

use gob_text::{Span, TextRange, TextSize};
use proptest::prelude::*;

use super::{FIXTURES, file, fixture};
use crate::grl::{Token, TokenKind, parse, parse_tokens};

const WORDS: &[&str] = &[
    "rule",
    "lang",
    "find",
    "where",
    "some",
    "no",
    "def",
    "report",
    "note",
    "fix",
    "unresolved",
    "example",
    "explain",
    "and",
    "or",
    "not",
    "any",
    "exists",
    "inside",
    "has",
    "directly",
    "in",
    "unit",
    "under",
    "before",
    "after",
    "adjoins",
    "reaches",
    "via",
    "within",
    "is",
    "matches",
    "attr",
    "as",
    "roles",
    "knob",
    "count",
    "calls",
    "resolves",
    "to",
    "fire",
    "known",
    "gap",
    "machine",
    "delete",
    "host",
    "manual",
    "true",
    "x",
    "f",
    "function",
    "list",
    "int",
    "file",
    "diff",
    "config",
    "because",
    "when",
    "needs",
    "severity",
    "error",
    "scope",
    "repo",
];

fn arb_kind(_len: u32) -> impl Strategy<Value = TokenKind> {
    let punct = prop_oneof![
        Just(TokenKind::LBrace),
        Just(TokenKind::RBrace),
        Just(TokenKind::LParen),
        Just(TokenKind::RParen),
        Just(TokenKind::LBracket),
        Just(TokenKind::RBracket),
        Just(TokenKind::Comma),
        Just(TokenKind::Colon),
        Just(TokenKind::Dot),
        Just(TokenKind::DotDot),
        Just(TokenKind::Eq),
        Just(TokenKind::EqEq),
        Just(TokenKind::Ne),
        Just(TokenKind::Lt),
        Just(TokenKind::Le),
        Just(TokenKind::Gt),
        Just(TokenKind::Ge),
        Just(TokenKind::Tilde),
        Just(TokenKind::Pipe),
        Just(TokenKind::Plus),
        Just(TokenKind::Minus),
        Just(TokenKind::Star),
        Just(TokenKind::Question),
        Just(TokenKind::Arrow),
    ];
    prop_oneof![
        6 => proptest::sample::select(WORDS).prop_map(|w| TokenKind::Ident((*w).to_owned())),
        4 => punct,
        1 => Just(TokenKind::RuleId("ABC001".into())),
        1 => Just(TokenKind::Polarity("P+".into())),
        1 => any::<u64>().prop_map(TokenKind::Int),
        1 => Just(TokenKind::Decimal("0.5".into())),
        1 => Just(TokenKind::Str("t{x}".into())),
        1 => Just(TokenKind::Str(String::new())),
    ]
}

fn span(a: u32, b: u32) -> Span {
    Span::new(file(), TextRange::new(TextSize::new(a), TextSize::new(b)))
}

const TEXT: &str = "x.y f.name 1 + 2 {}";

/// A bounded configuration: a few hundred cases keep the suite fast.
fn config() -> ProptestConfig {
    ProptestConfig::with_cases(384)
}

// frob:tests crates/gob-plan/src/grl/parse/mod.rs::parse_tokens
#[test]
fn arbitrary_token_streams_never_panic() {
    proptest!(config(), |(kinds in proptest::collection::vec(arb_kind(40), 0..120))| {
        let tokens: Vec<Token> = kinds
            .into_iter()
            .enumerate()
            .map(|(i, kind)| {
                let at = u32::try_from(i).unwrap_or(0);
                Token { kind, span: span(at, at + 1) }
            })
            .collect();
        let parsed = parse_tokens(file(), TEXT, &tokens);
        let again = parse_tokens(file(), TEXT, &tokens);
        prop_assert_eq!(parsed.errors.len(), again.errors.len());
        prop_assert_eq!(parsed.file.rules.len(), again.file.rules.len());
        if tokens.is_empty() {
            prop_assert!(parsed.file.rules.is_empty());
        }
    });
}

// frob:tests crates/gob-plan/src/grl/parse/mod.rs::parse
#[test]
fn arbitrary_text_never_panics() {
    proptest!(config(), |(src in "[ -~\n]{0,200}")| {
        let parsed = parse(file(), &src);
        for e in &parsed.errors {
            prop_assert!(usize::try_from(u32::from(e.span.range.end())).unwrap_or(usize::MAX) <= src.len());
        }
    });
}

// frob:tests crates/gob-plan/src/grl/parse/mod.rs::parse
#[test]
fn mutated_valid_rules_never_panic() {
    const PUNCT: &[&str] = &[
        "{", "}", "(", ")", "\"", "`", "[", "]", ",", ":", "->", "~", "|", "\"\"\"",
    ];
    proptest!(
        config(),
        |(
            which in 0..FIXTURES.len(),
            cuts in proptest::collection::vec((0usize..2000, 0usize..40), 0..4),
            inserts in proptest::collection::vec(
                (0usize..2000, proptest::sample::select(WORDS), proptest::sample::select(PUNCT)),
                0..4,
            ),
        )| {
            let mut src = fixture(FIXTURES[which]);
            for (at, len) in cuts {
                let at = at % (src.len() + 1);
                let end = (at + len).min(src.len());
                src.replace_range(at..end, "");
            }
            for (at, word, punct) in inserts {
                let at = at % (src.len() + 1);
                src.insert_str(at, &format!(" {word} {punct} "));
            }
            let parsed = parse(file(), &src);
            for e in &parsed.errors {
                prop_assert!(usize::try_from(u32::from(e.span.range.end())).unwrap_or(usize::MAX) <= src.len());
            }
        }
    );
}

// frob:tests crates/gob-plan/src/grl/parse/mod.rs::parse
#[test]
fn every_prefix_of_every_fixture_parses_without_panicking() {
    for name in FIXTURES {
        let src = fixture(name);
        for end in (0..src.len()).step_by(7) {
            let parsed = parse(file(), &src[..end]);
            for e in &parsed.errors {
                assert!(
                    usize::try_from(u32::from(e.span.range.end())).unwrap_or(usize::MAX) <= end
                );
            }
        }
    }
}
