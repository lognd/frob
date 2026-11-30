//! Bounded parsing: size cap, timeout, never panics.

use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gob_text::{TextRange, TextSize};

use crate::Language;
use crate::grammar::ts_language;

/// Knobs bounding a single parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseLimits {
    /// Largest accepted input in bytes (also capped at `u32::MAX`).
    pub max_bytes: u64,
    /// Wall-clock budget for the parse.
    pub timeout: Duration,
}

impl Default for ParseLimits {
    fn default() -> Self {
        Self {
            max_bytes: 2 * 1024 * 1024,
            timeout: Duration::from_secs(2),
        }
    }
}

/// Why a file could not be parsed into a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum UnresolvedReason {
    /// The input exceeded the size cap.
    #[error("input is {size} bytes, over the cap of {cap} bytes")]
    TooLarge {
        /// Input size in bytes.
        size: u64,
        /// The cap that was exceeded.
        cap: u64,
    },
    /// The parse exceeded its time budget.
    #[error("parse timed out")]
    TimedOut,
    /// The grammar is not compiled in or failed to load.
    #[error("grammar unavailable")]
    GrammarUnavailable,
    /// The input nests deeper than `MAX_NESTING`, so parsing and walking it could overflow the stack.
    #[error("input nests {depth} levels deep, over the cap of {cap}")]
    TooDeep {
        /// The deepest nesting found by the pre-scan.
        depth: usize,
        /// The cap that was exceeded.
        cap: usize,
    },
}

// frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
/// Deepest bracket, quote or indent nesting a file may have and still be parsed.
pub const MAX_NESTING: usize = 256;

// frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
/// Nesting depth above which a parse moves to a thread with [`PARSE_STACK_BYTES`] of stack.
const BIG_STACK_DEPTH: usize = 24;

// frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
/// Stack of the thread that parses a deeply nested file (address space only, committed on use).
pub const PARSE_STACK_BYTES: usize = 64 * 1024 * 1024;

// frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
/// The deepest nesting of `text` read as `language`, by one cheap pass that builds no tree.
///
/// Markdown counts container markers (`>`, list bullets) at the start of a line; YAML adds the
/// widest indent (two spaces a level) to its flow brackets; every other language counts
/// `{ [ (` against `} ] )`. Brackets inside strings are counted too, which only over-reports
/// pathological input.
#[must_use]
pub fn nesting_depth(language: Language, text: &str) -> usize {
    if language == Language::Markdown {
        return text.lines().map(container_depth).max().unwrap_or(0);
    }
    let (mut depth, mut deepest) = (0usize, 0usize);
    for b in text.bytes() {
        match b {
            b'{' | b'[' | b'(' => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            b'}' | b']' | b')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    if language == Language::Yaml {
        let indent = text
            .lines()
            .map(|l| l.bytes().take_while(|b| *b == b' ').count())
            .max()
            .unwrap_or(0);
        deepest += indent / 2;
    }
    deepest
}

/// Container markers (`>` and list bullets) stacked at the start of one markdown line.
fn container_depth(line: &str) -> usize {
    let mut rest = line;
    let mut n = 0;
    loop {
        rest = rest.trim_start_matches([' ', '\t']);
        if let Some(r) = rest.strip_prefix('>') {
            n += 1;
            rest = r;
        } else if let Some(r) = ["- ", "* ", "+ "].iter().find_map(|m| rest.strip_prefix(m)) {
            n += 1;
            rest = r;
        } else {
            return n;
        }
    }
}

/// Marker returned instead of a tree when parsing was not possible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unresolved {
    /// The language that was requested.
    pub language: Language,
    /// Why no tree was produced.
    pub reason: UnresolvedReason,
}

/// A parsed syntax tree together with its source text.
#[derive(Debug, Clone)]
pub struct ParsedTree {
    /// The language the tree was parsed as.
    pub language: Language,
    /// The tree-sitter tree.
    pub tree: tree_sitter::Tree,
    /// The exact text the tree was parsed from.
    pub text: Arc<str>,
}

impl ParsedTree {
    /// The root node of the tree.
    pub fn root(&self) -> tree_sitter::Node<'_> {
        self.tree.root_node()
    }

    /// True when the tree contains syntax errors or missing nodes.
    pub fn has_errors(&self) -> bool {
        self.root().has_error()
    }

    /// Converts a node's byte range to a [`TextRange`].
    ///
    /// Offsets are saturated at `u32::MAX`; `parse` rejects larger inputs so
    /// saturation cannot occur for trees it produced.
    pub fn node_range(&self, node: &tree_sitter::Node<'_>) -> TextRange {
        let clamp = |n: usize| TextSize::new(u32::try_from(n).unwrap_or(u32::MAX));
        TextRange::new(clamp(node.start_byte()), clamp(node.end_byte()))
    }
}

/// Outcome of [`parse`].
#[derive(Debug, Clone)]
pub enum ParseResult {
    /// A tree was produced (it may still contain error nodes).
    Parsed(ParsedTree),
    /// No tree; see the reason.
    Unresolved(Unresolved),
}

/// Parses `text` as `language` within `limits`; never panics.
pub fn parse(language: Language, text: &str, limits: &ParseLimits) -> ParseResult {
    let unresolved = |reason| {
        tracing::debug!(language = language.name(), %reason, "parse unresolved");
        ParseResult::Unresolved(Unresolved { language, reason })
    };
    let size = text.len() as u64;
    let cap = limits.max_bytes.min(u64::from(u32::MAX));
    if size > cap {
        return unresolved(UnresolvedReason::TooLarge { size, cap });
    }
    let Some(ts) = ts_language(language) else {
        return unresolved(UnresolvedReason::GrammarUnavailable);
    };
    let depth = nesting_depth(language, text);
    if depth > MAX_NESTING {
        return unresolved(UnresolvedReason::TooDeep {
            depth,
            cap: MAX_NESTING,
        });
    }
    if depth > BIG_STACK_DEPTH {
        return parse_on_big_stack(language, &ts, text, limits);
    }
    parse_with(language, &ts, text, limits)
}

// frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
/// [`parse_with`] on a scoped thread with [`PARSE_STACK_BYTES`] of stack.
fn parse_on_big_stack(
    language: Language,
    ts: &tree_sitter::Language,
    text: &str,
    limits: &ParseLimits,
) -> ParseResult {
    std::thread::scope(|scope| {
        let spawned = std::thread::Builder::new()
            .name("gob-parse".to_owned())
            .stack_size(PARSE_STACK_BYTES)
            .spawn_scoped(scope, || parse_with(language, ts, text, limits));
        match spawned {
            Ok(handle) => handle.join().unwrap_or_else(|_| {
                ParseResult::Unresolved(Unresolved {
                    language,
                    reason: UnresolvedReason::GrammarUnavailable,
                })
            }),
            Err(err) => {
                tracing::warn!(%err, "parse thread could not start; parsing in place");
                parse_with(language, ts, text, limits)
            }
        }
    })
}

/// Parse `text` with `ts` within `limits`; the size and depth checks are the caller's.
fn parse_with(
    language: Language,
    ts: &tree_sitter::Language,
    text: &str,
    limits: &ParseLimits,
) -> ParseResult {
    let unresolved = |reason| {
        tracing::debug!(language = language.name(), %reason, "parse unresolved");
        ParseResult::Unresolved(Unresolved { language, reason })
    };
    let size = text.len() as u64;
    let mut parser = tree_sitter::Parser::new();
    if let Err(err) = parser.set_language(ts) {
        tracing::warn!(language = language.name(), %err, "set_language failed");
        return unresolved(UnresolvedReason::GrammarUnavailable);
    }
    let bytes = text.as_bytes();
    let start = Instant::now();
    let timeout = limits.timeout;
    let mut on_progress = |_: &tree_sitter::ParseState| {
        if start.elapsed() >= timeout {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    };
    let options = tree_sitter::ParseOptions::new().progress_callback(&mut on_progress);
    let tree = parser.parse_with_options(
        &mut |offset, _| bytes.get(offset..).unwrap_or_default(),
        None,
        Some(options),
    );
    match tree {
        Some(tree) => {
            tracing::debug!(language = language.name(), size, "parsed");
            ParseResult::Parsed(ParsedTree {
                language,
                tree,
                text: Arc::from(text),
            })
        }
        None => unresolved(UnresolvedReason::TimedOut),
    }
}

#[cfg(test)]
#[allow(dead_code)] // helpers are unused when no grammar feature is enabled
pub(crate) mod tests {
    use super::*;

    pub(crate) fn parsed(language: Language, text: &str) -> ParsedTree {
        match parse(language, text, &ParseLimits::default()) {
            ParseResult::Parsed(t) => t,
            ParseResult::Unresolved(u) => panic!("unresolved: {u:?}"),
        }
    }

    fn too_large(language: Language) {
        let limits = ParseLimits {
            max_bytes: 8,
            ..ParseLimits::default()
        };
        match parse(language, "0123456789", &limits) {
            ParseResult::Unresolved(Unresolved {
                reason: UnresolvedReason::TooLarge { size: 10, cap: 8 },
                ..
            }) => {}
            other => panic!("expected TooLarge, got {other:?}"),
        }
    }

    fn tiny_timeout(language: Language, unit: &str) {
        let text = unit.repeat(20_000);
        let limits = ParseLimits {
            timeout: Duration::from_nanos(1),
            ..ParseLimits::default()
        };
        match parse(language, &text, &limits) {
            ParseResult::Parsed(_)
            | ParseResult::Unresolved(Unresolved {
                reason: UnresolvedReason::TimedOut,
                ..
            }) => {}
            other @ ParseResult::Unresolved(_) => panic!("unexpected {other:?}"),
        }
    }

    fn too_deep(language: Language, text: &str) {
        match parse(language, text, &ParseLimits::default()) {
            ParseResult::Unresolved(Unresolved {
                reason: UnresolvedReason::TooDeep { cap, .. },
                ..
            }) => assert_eq!(cap, MAX_NESTING),
            other => panic!("expected TooDeep, got {other:?}"),
        }
    }

    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    // frob:tests crates/gob-languages/src/parse.rs::nesting_depth
    #[test]
    fn nesting_depth_reads_brackets_quotes_and_yaml_indent() {
        assert_eq!(nesting_depth(Language::Rust, "fn f() { { [(1)] } }"), 4);
        assert_eq!(nesting_depth(Language::Markdown, "> > > text\n- a\n"), 3);
        assert_eq!(nesting_depth(Language::Markdown, "a > b (((\n"), 0);
        assert_eq!(nesting_depth(Language::Yaml, "a: [[1]]\n"), 2);
        assert_eq!(nesting_depth(Language::Yaml, "a:\n        b: 1\n"), 4);
    }

    #[cfg(feature = "rust")]
    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    // frob:tests crates/gob-languages/src/parse.rs::parse
    #[test]
    fn deeply_nested_rust_is_a_finding_not_a_crash() {
        let n = MAX_NESTING + 50;
        let hostile = format!("fn f() {}{}\n", "{".repeat(n), "}".repeat(n));
        too_deep(Language::Rust, &hostile);
    }

    #[cfg(feature = "rust")]
    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    // frob:tests crates/gob-languages/src/parse.rs::parse
    #[test]
    fn moderately_nested_rust_still_parses() {
        let n = 200;
        let deep = format!("fn f() {}{}\n", "{".repeat(n), "}".repeat(n));
        assert!(matches!(
            parse(Language::Rust, &deep, &ParseLimits::default()),
            ParseResult::Parsed(_)
        ));
    }

    #[cfg(feature = "rust")]
    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    // frob:tests crates/gob-languages/src/parse.rs::parse
    #[test]
    fn rust_nested_past_the_byte_cap_is_unresolved() {
        let huge = format!("fn f() {}{}\n", "{".repeat(100_000), "}".repeat(100_000));
        let limits = ParseLimits {
            max_bytes: u64::MAX,
            ..ParseLimits::default()
        };
        assert!(matches!(
            parse(Language::Rust, &huge, &limits),
            ParseResult::Unresolved(_)
        ));
    }

    #[cfg(feature = "markdown")]
    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    // frob:tests crates/gob-languages/src/parse.rs::parse
    #[test]
    fn deeply_nested_markdown_quotes_are_a_finding_not_a_crash() {
        too_deep(Language::Markdown, &format!("{} text\n", ">".repeat(300)));
        let ok = parse(
            Language::Markdown,
            &format!("{} text\n", "> ".repeat(100)),
            &ParseLimits::default(),
        );
        assert!(matches!(ok, ParseResult::Parsed(_)));
    }

    #[cfg(feature = "yaml")]
    // frob:ticket 01M8M9DVHTDQD0HC9G0BRDQX4J
    // frob:tests crates/gob-languages/src/parse.rs::parse
    #[test]
    fn deeply_nested_yaml_is_a_finding_not_a_crash() {
        too_deep(Language::Yaml, &format!("a: {}\n", "[".repeat(500)));
        let ok = parse(
            Language::Yaml,
            &format!("a: {}{}\n", "[".repeat(100), "]".repeat(100)),
            &ParseLimits::default(),
        );
        assert!(matches!(ok, ParseResult::Parsed(_)));
    }

    #[test]
    fn default_limits() {
        let l = ParseLimits::default();
        assert_eq!(l.max_bytes, 2 * 1024 * 1024);
        assert_eq!(l.timeout, Duration::from_secs(2));
    }

    #[cfg(feature = "rust")]
    #[test]
    fn rust_parses_and_limits() {
        let t = parsed(Language::Rust, "fn main() { let x = 1; }\n");
        assert!(!t.has_errors());
        assert!(parsed(Language::Rust, "fn (").has_errors());
        too_large(Language::Rust);
        tiny_timeout(Language::Rust, "fn f() { 1 + 2; }\n");
    }

    #[cfg(feature = "markdown")]
    #[test]
    fn markdown_parses_and_limits() {
        assert!(!parsed(Language::Markdown, "# Title\n\ntext\n").has_errors());
        too_large(Language::Markdown);
        tiny_timeout(Language::Markdown, "- item *emph*\n");
    }

    #[cfg(feature = "toml")]
    #[test]
    fn toml_parses_and_limits() {
        assert!(!parsed(Language::Toml, "[a]\nb = 1\n").has_errors());
        too_large(Language::Toml);
        tiny_timeout(Language::Toml, "k = [1, 2, 3]\n");
    }

    #[cfg(not(feature = "toml"))]
    #[test]
    fn disabled_feature_is_unavailable() {
        match parse(Language::Toml, "a = 1", &ParseLimits::default()) {
            ParseResult::Unresolved(u) => {
                assert_eq!(u.reason, UnresolvedReason::GrammarUnavailable);
            }
            other @ ParseResult::Parsed(_) => panic!("{other:?}"),
        }
    }

    #[test]
    fn web_grammars_parse_clean_and_report_errors() {
        let cases: [(Language, &str, &str); 11] = [
            (
                Language::C,
                "int main(void) { return 0; }\n",
                "int main( { ;; ",
            ),
            (
                Language::Cpp,
                "int main() { return 0; }\n",
                "int main( { ;; ",
            ),
            (Language::TypeScript, "let x: number = 1;\n", "let x: = ;"),
            (Language::Tsx, "const a = <b>{1}</b>;\n", "const a = <b>{;"),
            (Language::JavaScript, "let x = 1;\n", "let = ;"),
            (Language::Jsx, "const a = <b>{1}</b>;\n", "const a = <b>{;"),
            (Language::Css, "a { color: red; }\n", "a { color: ;; { "),
            (Language::Scss, "$a: 1;\na { b: $a; }\n", "a { b: ;; { "),
            (Language::Html, "<p class=\"a\">hi</p>\n", "<div <<\"x>>\n"),
            (
                Language::Zig,
                "pub fn main() void {}\n",
                "pub fn main( { ;; ",
            ),
            (
                Language::Cuda,
                "__global__ void k() {}\n",
                "__global__ void k( { ;; ",
            ),
        ];
        for (l, good, bad) in cases {
            assert!(!parsed(l, good).has_errors(), "{l:?}");
            assert!(parsed(l, bad).has_errors(), "{l:?}");
            too_large(l);
            tiny_timeout(l, good);
        }
    }
}
