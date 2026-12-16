//! C half of `frob release bump`: the project version of `CMakeLists.txt` and `meson.build`.
//!
//! Both declare the version in their one `project(...)` call: `project(name VERSION 1.2.3 ...)` for `CMake`,
//! `project('name', 'c', version: '1.2.3')` for Meson. The call is found by tokenising the file (comments and
//! quoted strings are skipped, so a `project(` in either is not mistaken for the call) and the version token's
//! text is replaced in place. `CMake`'s `VERSION` is numeric `major.minor.patch.tweak`, so a pre-release or build
//! suffix of the requested version is not written there.

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP

use std::ops::Range;
use std::path::Path;

use crate::bump::BumpError;
use crate::bump_more::{Planned, changed, check, read};

/// One token of a build file: a bare word, a quoted string (range is the text inside the quotes) or punctuation.
#[derive(Debug, PartialEq, Eq)]
enum Tok {
    Word(Range<usize>),
    Str(Range<usize>),
    Punct(u8),
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// Index of the closing quote of the string opened by `b[i]`, or the end of the text when unterminated.
fn quote_end(b: &[u8], i: usize) -> usize {
    let mut j = i + 1;
    while let Some(&c) = b.get(j) {
        if c == b'\\' {
            j += 2;
        } else if c == b[i] {
            return j;
        } else {
            j += 1;
        }
    }
    b.len()
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The tokens of `text`; whitespace and `#` comments are dropped.
fn tokens(text: &str) -> Vec<Tok> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&c) = b.get(i) {
        match c {
            _ if c.is_ascii_whitespace() => i += 1,
            b'#' => {
                i += b[i..]
                    .iter()
                    .position(|&x| x == b'\n')
                    .unwrap_or(b.len() - i);
            }
            b'"' | b'\'' => {
                let end = quote_end(b, i);
                out.push(Tok::Str(i + 1..end));
                i = end + 1;
            }
            b'(' | b')' | b':' | b',' => {
                out.push(Tok::Punct(c));
                i += 1;
            }
            _ => {
                let len = b[i..]
                    .iter()
                    .position(|&x| {
                        x.is_ascii_whitespace()
                            || matches!(x, b'(' | b')' | b':' | b',' | b'#' | b'"' | b'\'')
                    })
                    .unwrap_or(b.len() - i);
                out.push(Tok::Word(i..i + len));
                i += len;
            }
        }
    }
    out
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The tokens between the parentheses of the first `project(` call.
fn project_args<'t>(text: &str, toks: &'t [Tok]) -> Option<&'t [Tok]> {
    let at = toks.windows(2).position(|w| {
        matches!(&w[0], Tok::Word(r) if text[r.clone()].eq_ignore_ascii_case("project"))
            && w[1] == Tok::Punct(b'(')
    })?;
    let args = &toks[at + 2..];
    let mut depth = 1usize;
    let end = args.iter().position(|t| {
        match t {
            Tok::Punct(b'(') => depth += 1,
            Tok::Punct(b')') => depth -= 1,
            _ => {}
        }
        depth == 0
    })?;
    Some(&args[..end])
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The range of the version value inside a `CMake` `project(...)` call: the token after `VERSION`.
fn cmake_span(text: &str, args: &[Tok]) -> Option<Range<usize>> {
    let at = args
        .iter()
        .position(|t| matches!(t, Tok::Word(r) if &text[r.clone()] == "VERSION"))?;
    match args.get(at + 1)? {
        Tok::Word(r) | Tok::Str(r) => Some(r.clone()),
        Tok::Punct(_) => None,
    }
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The range of the version value inside a Meson `project(...)` call: the string after `version:`.
fn meson_span(text: &str, args: &[Tok]) -> Option<Range<usize>> {
    let at = args
        .iter()
        .position(|t| matches!(t, Tok::Word(r) if &text[r.clone()] == "version"))?;
    match (args.get(at + 1)?, args.get(at + 2)?) {
        (Tok::Punct(b':'), Tok::Str(r)) => Some(r.clone()),
        _ => None,
    }
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// The range of the literal project version in `text`, by the rules of `rel`'s build system.
fn version_span(rel: &str, text: &str) -> Option<Range<usize>> {
    let toks = tokens(text);
    let args = project_args(text, &toks)?;
    let span = if rel == "CMakeLists.txt" {
        cmake_span(text, args)?
    } else {
        meson_span(text, args)?
    };
    (!text[span.clone()].contains('$')).then_some(span)
}

// frob:ticket 01M9YNJ7F8C2B71C4Q0TB40B2T
/// The version text to write: `CMake` takes only the numeric part.
fn written(rel: &str, version: &str) -> String {
    match (rel, gob_version::parse_semver(version)) {
        ("CMakeLists.txt", Ok(v)) => {
            let [major, minor, patch] = v.core();
            format!("{major}.{minor}.{patch}")
        }
        _ => version.to_owned(),
    }
}

// frob:ticket 01M9GMGPW1G2YGVV32K5Y0N6MP
/// Every C edit of a bump to `version`, and the version of the first build file before it.
///
/// `None` when the root has neither `CMakeLists.txt` nor `meson.build` declaring a literal project version.
///
/// # Errors
/// [`BumpError`] for a non-semver version, a downgrade without `allow_downgrade` or an unreadable file.
pub(crate) fn plan(
    root: &Path,
    version: &str,
    allow_downgrade: bool,
) -> Result<Option<Planned>, BumpError> {
    let mut found = Vec::new();
    for rel in ["CMakeLists.txt", "meson.build"] {
        if !root.join(rel).is_file() {
            continue;
        }
        let text = read(root, rel)?;
        if let Some(span) = version_span(rel, &text) {
            found.push((rel, text, span));
        }
    }
    let Some((_, first, span)) = found.first() else {
        return Ok(None);
    };
    let old = first[span.clone()].to_owned();
    check(&old, version, allow_downgrade)?;
    let mut edits = Vec::new();
    for (rel, text, span) in found {
        let mut new = text.clone();
        new.replace_range(span, &written(rel, version));
        edits.extend(changed(rel, text, new));
    }
    Ok(Some((edits, Some(old))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const CMAKE: &str = "cmake_minimum_required(VERSION 3.20)\n# project(fake VERSION 9.9.9)\nproject(demo\n  VERSION 1.0.0 # the one\n  LANGUAGES C)\n";
    const MESON: &str = "project('demo', 'c',\n  version : '1.0.0',\n  license: 'MIT')\n";

    // frob:tests crates/frob-release/src/bump_c.rs::version_span
    #[test]
    fn the_cmake_project_call_is_found_past_comments_and_other_version_keywords() {
        let r = version_span("CMakeLists.txt", CMAKE).unwrap();
        assert_eq!(&CMAKE[r], "1.0.0");
        let var = "project(demo VERSION ${V})";
        assert!(version_span("CMakeLists.txt", var).is_none());
    }

    // frob:tests crates/frob-release/src/bump_c.rs::version_span
    #[test]
    fn the_meson_version_keyword_argument_is_found_inside_its_quotes() {
        let r = version_span("meson.build", MESON).unwrap();
        assert_eq!(&MESON[r], "1.0.0");
        assert!(version_span("meson.build", "project('demo', 'c')").is_none());
    }

    // frob:tests crates/frob-release/src/bump_c.rs::plan
    #[test]
    fn both_build_files_follow_the_version_and_cmake_drops_a_pre_release() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("CMakeLists.txt"), CMAKE).unwrap();
        fs::write(d.path().join("meson.build"), MESON).unwrap();
        let (edits, old) = plan(d.path(), "1.1.0-rc.1", false).unwrap().unwrap();
        assert_eq!(old.as_deref(), Some("1.0.0"));
        assert_eq!(edits[0].new, CMAKE.replacen("1.0.0", "1.1.0", 1));
        assert_eq!(edits[1].new, MESON.replace("1.0.0", "1.1.0-rc.1"));
    }

    // frob:tests crates/frob-release/src/bump_c.rs::plan
    #[test]
    fn no_build_file_plans_nothing_and_a_downgrade_is_refused() {
        let d = tempfile::tempdir().unwrap();
        assert!(plan(d.path(), "1.0.0", false).unwrap().is_none());
        fs::write(d.path().join("meson.build"), MESON).unwrap();
        assert!(matches!(
            plan(d.path(), "0.5.0", false),
            Err(BumpError::Downgrade { .. })
        ));
    }
}
