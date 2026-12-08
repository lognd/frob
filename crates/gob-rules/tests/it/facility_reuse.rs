//! Ratchet: a shared facility is consumed, not re-implemented.
//!
//! A facility such as `gob_symbols::is_test_path` exists so every checker answers one question the
//! same way. The failure this guards against is the quiet one: the facility is there, most callers
//! use it, and one more rule grows its own copy that drifts. Each row of [`FACILITIES`] names the
//! facility, the module that owns it, a signature of a hand-rolled copy, and (in [`ALLOWLIST`]) the
//! ticketed copies that are deliberate. The allowlist can only shrink: an entry that no longer
//! matches fails, exactly like the `text_scan_needs` ratchet.
//!
//! How false positives stay low:
//! - only non-test source is read (`crates/*/src`, cut at the first `#[cfg(test)]`, and any file
//!   named `tests.rs` or under a `tests` directory is skipped), and `//` comment lines are ignored;
//! - the facility's own crate path is the canonical owner and is never a hit;
//! - a signature is a string literal that names a test path convention (`"tests/"`, `".spec."`,
//!   `"__tests__"`), two adjacent test-directory literals (`"tests" | "benches"`), or a segment
//!   compared to one (`seg == "tests"`), so a bare `"test"` argument, an assert message or a
//!   directive verb is not a hit;
//! - a graph walk is only a hit when its enclosing fn walks something call-graph shaped (a
//!   callee, caller, successor or dependent) with a visited set, so an AST or directory walk
//!   (which the shared facility does not cover) is not flagged.
//!
//! `cargo test -p gob-rules --test it facility_reuse::report -- --ignored --nocapture` prints the
//! consumer count per facility; the same counts head every failure message.
#![allow(
    clippy::disallowed_methods,
    reason = "a source scan reads the disk, not a walked Core"
)]
#![allow(
    clippy::unnecessary_debug_formatting,
    reason = "Path::display is banned (PATH001); a failure message shows the quoted path"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::text_scan_needs::{FN_LINE, Src, block_from, load_crate};

/// How a copy of a facility shows up in source.
enum Signature {
    /// One code line that matches `sig` and not `ignore`.
    Line {
        sig: &'static LazyLock<Regex>,
        ignore: &'static LazyLock<Regex>,
    },
    /// A worklist loop (`while let Some(..) = work.pop()`) in a fn whose body matches `graph` and
    /// `guard`.
    Loop {
        walk: &'static LazyLock<Regex>,
        graph: &'static LazyLock<Regex>,
        guard: &'static LazyLock<Regex>,
    },
}

/// One shared facility.
struct Facility {
    /// Its name in messages and in [`ALLOWLIST`].
    name: &'static str,
    /// The path prefix (under `crates/`) of the module that owns it; never a hit.
    canonical: &'static str,
    /// A line that consumes the facility.
    consumer: &'static LazyLock<Regex>,
    /// What a hand-rolled copy looks like.
    signature: Signature,
}

/// A literal that names a test path convention, or a test directory compared to a segment.
static TEST_PATH_SIG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#""[^"\n]*(?:\btests?/|/tests?/|_tests?\.|\.(?:test|spec)\.|__tests__)[^"\n]*""#,
        r#"|"(?:tests?|spec|__tests__|e2e|__mocks__|fixtures|benches|examples|mocks)"\s*[|,]\s*"(?:tests?|spec|__tests__|e2e|__mocks__|fixtures|benches|examples|mocks)""#,
        r#"|[=!]=\s*"(?:tests|benches|__tests__)""#,
    ))
    .expect("test-path signature compiles")
});

/// A line that looks like a hit but is a directive verb or a record kind, not a path segment.
static TEST_PATH_IGNORE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"\.(?:verb|kind|namespace|op|status|origin)\b|frob:tests|\bvec!\[|\.test\.ts\b\s*\)",
    )
    .expect("test-path ignore compiles")
});

/// A call of the shared test-path predicate.
static TEST_PATH_USE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\bis_test_path\(").expect("consumer compiles"));

/// A worklist loop popping the next node.
static WORKLIST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"while let Some\([^)]*\)\s*=\s*\w+\.(?:pop|pop_front|pop_back)\(\)")
        .expect("worklist compiles")
});

/// A fn body that walks call-graph shaped data.
static CALL_GRAPH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:call(?:ees?|ers?|s|target|_graph|graph|_edges|_hops)|successors|dependents|reverse_deps)\w*")
        .expect("call graph compiles")
});

/// A visited-set insertion.
static VISITED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:seen|visited|reached|done|expanded|marked)\w*\.insert\(")
        .expect("visited compiles")
});

/// A call of the shared reachability walk.
static REACH_USE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\breach::reachable\b|\breach::\{[^}]*\breachable\b").expect("consumer compiles")
});

/// The shared facilities this check watches.
static FACILITIES: LazyLock<Vec<Facility>> = LazyLock::new(|| {
    vec![
        Facility {
            name: "gob_symbols::is_test_path",
            canonical: "gob-symbols/src/",
            consumer: &TEST_PATH_USE,
            signature: Signature::Line {
                sig: &TEST_PATH_SIG,
                ignore: &TEST_PATH_IGNORE,
            },
        },
        Facility {
            name: "gob_ir::reach::reachable",
            canonical: "gob-ir/src/reach.rs",
            consumer: &REACH_USE,
            signature: Signature::Loop {
                walk: &WORKLIST,
                graph: &CALL_GRAPH,
                guard: &VISITED,
            },
        },
    ]
});

/// Deliberate copies, each as (facility, file under `crates/`, ticket that owns the decision).
/// This list can only shrink: an entry that no longer matches fails the check.
const ALLOWLIST: &[(&str, &str, &str)] = &[
    // runner discovery: the JS runner's own test-file kinds.
    (
        "gob_symbols::is_test_path",
        "frob-evidence/src/coverage/js.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // runner discovery: vitest/jest `.test.`/`.spec.` file kinds.
    (
        "gob_symbols::is_test_path",
        "frob-tests/src/node.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // Cargo target directories that never ship.
    (
        "gob_symbols::is_test_path",
        "gob-dev/src/package_includes.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // TESTQ support directories, narrower than a test path.
    (
        "gob_symbols::is_test_path",
        "grimble-lints/src/testq/ctx.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // Cargo auto-discovered target directories (tests, benches, examples).
    (
        "gob_symbols::is_test_path",
        "grimble-bind/src/caps.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // the mdtest resource directory, not a test path.
    (
        "gob_symbols::is_test_path",
        "gob-mdtest/src/coverage.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // story prefixes that are not user-visible behavior.
    (
        "gob_symbols::is_test_path",
        "frob-pm/src/legacy/story.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // symref qualifier segment (`mod tests`), not a file path.
    (
        "gob_symbols::is_test_path",
        "gob-directives/src/bind.rs",
        "01M9B0NDK2BPXCEKGP5D5J3MQ5",
    ),
    // symref qualifier segment (`mod tests`), not a file path.
    (
        "gob_symbols::is_test_path",
        "grimble-bind/src/eval.rs",
        "01M9B0NDK2BPXCEKGP5D5J3MQ5",
    ),
    // default `[log] exempt` globs duplicate the path conventions.
    (
        "gob_symbols::is_test_path",
        "grimble-check/src/config.rs",
        "01M9B0NDK2BPXCEKGP5D5J3MQ5",
    ),
    // `owns` selector text heuristic, not a path.
    (
        "gob_symbols::is_test_path",
        "grimble-model/src/check.rs",
        "01M9B0NDK2BPXCEKGP5D5J3MQ5",
    ),
    // Cargo target directories (`ROOT_DIRS`) and a symref `mod tests` segment.
    (
        "gob_symbols::is_test_path",
        "frob-tests/src/catalog.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // Bench files are dead-code roots, a narrower question than a test path.
    (
        "gob_symbols::is_test_path",
        "grimble-arch/src/dead.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
    // Best-status propagation (`Status::meet`), which plain reachability cannot express.
    (
        "gob_ir::reach::reachable",
        "gob-ir/src/hot.rs",
        "01M9B0FXDB9PHVF25002MVT46A",
    ),
];

/// One copy found in source.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Hit {
    facility: &'static str,
    /// The file under `crates/`, `/`-separated.
    file: String,
    line: usize,
    code: String,
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// The non-test source of every crate, canonical owners and test-only files left in (callers filter).
fn workspace() -> Vec<Src> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut all = Vec::new();
    for entry in fs::read_dir(&crates)
        .expect("crates dir readable")
        .flatten()
    {
        all.extend(load_crate(&crates, &entry.path().join("src")));
    }
    all
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// The `/`-separated path of `src` under `crates/`.
fn rel(src: &Src) -> String {
    gob_path::forward_slashes(&src.path)
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// True for a file that only holds tests (`tests.rs`, anything under a `tests` directory).
fn is_test_only(file: &str) -> bool {
    file.rsplit('/').next() == Some("tests.rs") || file.split('/').any(|c| c == "tests")
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// Source files that count for `facility`: not the canonical owner, not test-only.
fn candidates<'a>(facility: &Facility, all: &'a [Src]) -> Vec<(&'a Src, String)> {
    all.iter()
        .map(|s| (s, rel(s)))
        .filter(|(_, file)| !file.starts_with(facility.canonical) && !is_test_only(file))
        .collect()
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// 1-based line of byte `at` in `text`.
fn line_of(text: &str, at: usize) -> usize {
    text[..at].matches('\n').count() + 1
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// Copies of a line-shaped signature in one file.
fn line_hits(name: &'static str, file: &str, text: &str, sig: &Regex, ignore: &Regex) -> Vec<Hit> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let code = line.trim_start();
            let hit = !code.starts_with("//") && sig.is_match(code) && !ignore.is_match(code);
            hit.then(|| Hit {
                facility: name,
                file: file.to_owned(),
                line: i + 1,
                code: code.to_owned(),
            })
        })
        .collect()
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// Copies of a loop-shaped signature in one file: a worklist loop in a fn that also matches
/// `graph` and `guard`.
fn loop_hits(
    name: &'static str,
    file: &str,
    text: &str,
    walk: &Regex,
    graph: &Regex,
    guard: &Regex,
) -> Vec<Hit> {
    walk.find_iter(text)
        .filter_map(|m| {
            let start = FN_LINE.find_iter(&text[..m.start()]).last()?.start();
            let body = &text[block_from(text, start)?];
            let walks_calls = graph.is_match(body) && guard.is_match(body);
            walks_calls.then(|| Hit {
                facility: name,
                file: file.to_owned(),
                line: line_of(text, m.start()),
                code: m.as_str().to_owned(),
            })
        })
        .collect()
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// Every copy of `facility`'s signature outside its canonical module.
fn copies(facility: &Facility, all: &[Src]) -> Vec<Hit> {
    candidates(facility, all)
        .into_iter()
        .flat_map(|(src, file)| match &facility.signature {
            Signature::Line { sig, ignore } => {
                line_hits(facility.name, &file, &src.text, sig, ignore)
            }
            Signature::Loop { walk, graph, guard } => {
                loop_hits(facility.name, &file, &src.text, walk, graph, guard)
            }
        })
        .collect()
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// The files that consume `facility`.
fn consumers(facility: &Facility, all: &[Src]) -> BTreeSet<String> {
    candidates(facility, all)
        .into_iter()
        .filter(|(src, _)| facility.consumer.is_match(&src.text))
        .map(|(_, file)| file)
        .collect()
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// `facility: N consumer files in M crates, K copies`, one line per facility.
fn counts(all: &[Src]) -> String {
    FACILITIES
        .iter()
        .map(|f| {
            let used = consumers(f, all);
            let crates: BTreeSet<&str> = used
                .iter()
                .filter_map(|file| file.split('/').next())
                .collect();
            format!(
                "{}: {} consumer files in {} crates, {} copies ({} allowed)",
                f.name,
                used.len(),
                crates.len(),
                copies(f, all).len(),
                ALLOWLIST.iter().filter(|(n, ..)| *n == f.name).count()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
/// True when `hit` is covered by an allowlist entry (same facility, same file).
fn allowed(hit: &Hit) -> bool {
    ALLOWLIST
        .iter()
        .any(|(name, file, _)| *name == hit.facility && *file == hit.file)
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
// frob:tests crates/gob-rules/tests/it/facility_reuse.rs::copies
#[test]
fn no_new_copy_of_a_shared_facility() {
    let all = workspace();
    let fresh: Vec<String> = FACILITIES
        .iter()
        .flat_map(|f| copies(f, &all))
        .filter(|h| !allowed(h))
        .map(|h| format!("{}: {}:{}: {}", h.facility, h.file, h.line, h.code))
        .collect();
    assert!(
        fresh.is_empty(),
        "a shared facility exists for each of these; call it instead of re-implementing it (or add a ticketed ALLOWLIST entry):\n{}\n\nconsumers today:\n{}",
        fresh.join("\n"),
        counts(&all)
    );
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
// frob:tests crates/gob-rules/tests/it/facility_reuse.rs::copies
#[test]
fn allowlist_holds_only_current_copies() {
    let all = workspace();
    let found: Vec<Hit> = FACILITIES.iter().flat_map(|f| copies(f, &all)).collect();
    let stale: Vec<String> = ALLOWLIST
        .iter()
        .filter(|(name, file, _)| !found.iter().any(|h| h.facility == *name && h.file == *file))
        .map(|(name, file, ticket)| format!("{name} {file} ({ticket})"))
        .collect();
    assert!(
        stale.is_empty(),
        "allowlist entries that no longer match (delete them): {stale:?}"
    );
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
// frob:tests crates/gob-rules/tests/it/facility_reuse.rs::consumers
#[test]
fn every_facility_has_consumers() {
    let all = workspace();
    let unused: Vec<&str> = FACILITIES
        .iter()
        .filter(|f| consumers(f, &all).len() < 2)
        .map(|f| f.name)
        .collect();
    assert!(
        unused.is_empty(),
        "a facility with fewer than two consumers is not shared, or its consumer pattern is stale: {unused:?}\n{}",
        counts(&all)
    );
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
// frob:tests crates/gob-rules/tests/it/facility_reuse.rs::line_hits
#[test]
fn test_path_signature_flags_copies_and_spares_verbs() {
    let hit =
        |code: &str| !line_hits("f", "a.rs", code, &TEST_PATH_SIG, &TEST_PATH_IGNORE).is_empty();
    assert!(hit("name.contains(\".spec.\")"));
    assert!(hit("let in_tests = p.starts_with(\"tests/\");"));
    assert!(hit("matches!(d, \"tests\" | \"benches\")"));
    assert!(hit("segs.iter().any(|s| s == \"tests\")"));
    assert!(!hit("d.verb == \"tests\""));
    assert!(!hit("// a path under \"tests/\""));
    assert!(!hit("let kind = \"test\";"));
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
// frob:tests crates/gob-rules/tests/it/facility_reuse.rs::loop_hits
#[test]
fn worklist_signature_needs_a_call_graph_and_a_visited_set() {
    let hit =
        |code: &str| !loop_hits("f", "a.rs", code, &WORKLIST, &CALL_GRAPH, &VISITED).is_empty();
    let walk =
        "fn f() { while let Some(n) = stack.pop() { if seen.insert(n) { push(callees(n)); } } }";
    assert!(hit(walk));
    assert!(!hit(
        "fn f() { while let Some(n) = stack.pop() { if seen.insert(n) { push(children(n)); } } }"
    ));
    assert!(!hit(
        "fn f() { while let Some(n) = stack.pop() { push(callees(n)); } }"
    ));
}

// frob:ticket 01M9B0FXDB9PHVF25002MVT46A
// frob:tests crates/gob-rules/tests/it/facility_reuse.rs::counts
#[test]
#[ignore = "prints the consumer count per shared facility"]
fn report() {
    let all = workspace();
    println!("{}", counts(&all));
    for f in FACILITIES.iter() {
        for h in copies(f, &all) {
            println!("copy {}: {}:{}: {}", h.facility, h.file, h.line, h.code);
        }
    }
}
