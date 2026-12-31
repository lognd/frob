//! Markdown corpus harness: fenced blocks as rule tests with positive controls.
//!
//! A markdown file is a suite; fenced blocks whose info string carries
//! `expect=fire|clean|unresolved|notapplicable` are cases. See `FORMAT.md` in the crate root for the
//! full grammar; in brief:
//!
//! - info string: `lang rule=ID expect=fire|clean|unresolved|notapplicable [reason=R]
//!   [subjects=N|subjects>=N] [config="toml"] [file=name]`
//! - headings form a tree: a section is a test or a group, never both; `file=` blocks add files to
//!   a case, `toml` blocks configure a section and its descendants (child overrides parent)
//! - suite default rule: `<!-- mdtest: rule=ID -->`
//! - markers `// error: [COL] ID "substring"` (also
//!   `unresolved[REASON]`; column, rule and message optional; a bare `error:`
//!   means the rule under test) assert a finding on that line of the block;
//!   a marker alone on its line applies to the next non-marker line.
//! - positive controls: each rule named in a file needs one fire and one
//!   clean block, else the file fails with [`MissingControl`].
//! - inline snapshots: a ```` ```snapshot ```` fence after a case records its rendered diagnostics;
//!   `FROB_MDTEST_UPDATE=1` ([`UPDATE_ENV`]) inserts, rewrites or removes it in place.
//!
//! # Panics
//!
//! Each case runs inside `catch_unwind`: a panicking runner fails that one case (reported with the
//! fence line and panic message) and the rest of the corpus still runs. A known panic is pinned
//! with `<!-- expect-panic: SUBSTRING -->` on the line(s) before the block; the case passes only
//! if the runner panics with a message containing the substring (an empty substring accepts any
//! panic) and fails with "expected to panic but did not" otherwise. See `FORMAT.md`.
//!
//! # The `mdtest!` macro
//!
//! `mdtest!(dir = "tests/mdtest", runner = my_fn)` expands to ONE `#[test]`
//! per invocation (named `mdtest_corpus` by default, or `name = ident`).
//! That test walks the directory at run time, prints one `ok`/`FAIL` line
//! per file in its panic message, and fails if any file fails. Chosen over
//! per-file tests because it needs no build script or compile-time
//! discovery; use several invocations (with `name`) for several corpora.
//!
//! ```ignore
//! fn my_runner(case: &gob_mdtest::Case) -> Vec<gob_rules::Finding> { vec![] }
//! gob_mdtest::mdtest!(dir = "tests/mdtest", runner = my_runner);
//! ```

mod contain;
pub mod coverage;
pub mod garbage;
pub mod matrix;
pub mod opaque;
mod parse;
mod run;
mod section;

pub use parse::{
    Block, BlockFile, Expect, Marker, ParseError, Parsed, SnapshotFence, Subjects, parse_document,
    parse_suite,
};
pub use run::{
    Case, CaseFile, CaseOutput, CaseReport, CaseResult, FileReport, Missing, MissingControl,
    Report, Runner, SnapshotMode, UPDATE_ENV, run_dir, run_file, run_file_with,
};

/// Crate manifest directory: the run-time `CARGO_MANIFEST_DIR` cargo sets, else `compile_time`.
///
/// Shared target dirs reuse test binaries across worktrees, so the compile-time
/// value may name a removed checkout.
#[must_use]
pub fn manifest_dir(compile_time: &str) -> std::path::PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR").map_or_else(
        || std::path::PathBuf::from(compile_time),
        std::path::PathBuf::from,
    )
}

/// The workspace root: two levels above the crate manifest directory (`crates/<crate>`).
// frob:ticket 01MB6VFE572X00Z1AJ7DBQ1YPN
pub(crate) fn workspace_root(compile_time_manifest: &str) -> std::path::PathBuf {
    manifest_dir(compile_time_manifest)
        .ancestors()
        .nth(2)
        .expect("crate lives two levels below the workspace root")
        .to_owned()
}

/// Render `dir` for the `mdtest!` failure message, so consumer crates never call `Path::display` through the macro.
#[doc(hidden)]
pub fn shown(dir: &std::path::Path) -> String {
    gob_path::Shown::of(dir).to_string()
}

/// Generate a `#[test]` running every markdown file under `dir` (relative to the crate).
#[macro_export]
macro_rules! mdtest {
    (dir = $dir:expr, runner = $runner:expr $(,)?) => {
        $crate::mdtest!(name = mdtest_corpus, dir = $dir, runner = $runner);
    };
    (name = $name:ident, dir = $dir:expr, runner = $runner:expr $(,)?) => {
        #[test]
        fn $name() {
            let dir = $crate::manifest_dir(env!("CARGO_MANIFEST_DIR")).join($dir);
            let report = $crate::run_dir(&dir, &$crate::Runner::new($runner));
            assert!(
                !report.files.is_empty(),
                "no markdown files under {}",
                $crate::shown(&dir)
            );
            assert!(
                report.passed(),
                "mdtest corpus failed:\n{}",
                report.render()
            );
        }
    };
}

/// Generate the `#[test]` running every rule's colocated `.md` under `src/rules` (D107), reporting each by rule and file.
#[macro_export]
macro_rules! rule_suite {
    (runner = $runner:expr $(,)?) => {
        $crate::mdtest!(name = rule_suite, dir = "src/rules", runner = $runner);
    };
    (dir = $dir:expr, runner = $runner:expr $(,)?) => {
        $crate::mdtest!(name = rule_suite, dir = $dir, runner = $runner);
    };
}
