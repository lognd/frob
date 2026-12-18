//! The packaging guard: a publishable crate's non-test `include_str!`, `include_bytes!` and
//! `include!` must resolve inside the crate directory.
//!
//! `cargo publish` verifies the packaged tarball, which holds only the crate's own files, so a
//! macro that reaches out of the crate (`../../../packs/x.toml`) builds in the workspace and
//! fails in the tarball. The check is static and reads no cargo output, so it runs in
//! `cargo dev gen` (GEN001 in CI) in well under a second. The fix for a hit is a mirror under
//! the crate's `embedded/` directory, produced by [`crate::embedded`].

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18

use std::path::{Path, PathBuf};

use gob_path::normalize_keeping_parents;

/// The macros whose argument is a file path read at compile time.
const MACROS: [&str; 3] = ["include_str!", "include_bytes!", "include!"];

/// The `gob-cli` macro that embeds generated rule pages, named by id, from the calling crate.
const RULE_PAGES: &str = "rule_pages!";

/// Where `rule_pages!` reads a crate's pages, relative to the crate directory.
pub const RULE_PAGES_DIR: &str = "embedded/docs/reference/rules";

/// The `gob-cli` macro that embeds a product's tutorial topic files, named by id.
const TUTORIAL_TOPICS: &str = "tutorial_topics!";

/// Where `tutorial_topics!` reads a product's topics, relative to the crate directory (then `<product>/<id>.md`).
pub const TUTORIAL_DIR: &str = "embedded/docs/tutorial";

/// Directories under `src` that hold test or example code and never ship in a build.
const TEST_DIRS: [&str; 3] = ["tests", "benches", "examples"];

/// Why the guard could not complete or found a defect.
#[derive(Debug, thiserror::Error)]
pub enum GuardError {
    /// A directory or file could not be read.
    #[error("read {}: {source}", gob_path::Shown::with_home(path, None))]
    Io {
        /// The path.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// A manifest is not valid TOML.
    #[error("parse {}: {source}", gob_path::Shown::with_home(path, None))]
    Parse {
        /// The manifest path.
        path: PathBuf,
        /// Underlying error.
        source: toml::de::Error,
    },
    /// Include macros that leave their crate directory.
    #[error("{}", .0.join("\n"))]
    Escapes(Vec<String>),
}

/// One include macro argument as written in the source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawInclude {
    /// The string literal, unescaped only for `\"` and `\\`.
    pub path: String,
    /// Written as `concat!(env!("CARGO_MANIFEST_DIR"), "<path>")`, so relative to the crate dir.
    pub from_manifest: bool,
}

/// One resolved include: the file holding the macro and the file it reads, both repo-relative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Include {
    /// Source file containing the macro, `/`-separated.
    pub file: String,
    /// The path the macro reads, normalized, `/`-separated; starts with `..` when above the repo.
    pub target: String,
}

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18
/// The part of `text` that is not a trailing `#[cfg(test)] mod`: includes there never ship.
pub fn strip_test_tail(text: &str) -> &str {
    let mut offset = 0;
    let mut lines = text.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        if line.trim() == "#[cfg(test)]"
            && lines.peek().is_some_and(|next| {
                let next = next.trim_start();
                next.starts_with("mod ") || next.starts_with("pub mod ")
            })
        {
            return &text[..offset];
        }
        offset += line.len();
    }
    text
}

/// The string literal starting at `s` (which begins with `"`), and the text after its closing quote.
fn string_literal(s: &str) -> Option<(String, &str)> {
    let body = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &body[i + 1..])),
            '\\' => {
                let (_, escaped) = chars.next()?;
                out.push(escaped);
            }
            other => out.push(other),
        }
    }
    None
}

/// The argument of the include macro whose `(` has just been consumed, if it is a path literal.
fn include_argument(args: &str) -> Option<RawInclude> {
    let args = args.trim_start();
    if let Some(rest) = args.strip_prefix("concat!") {
        let rest = rest.trim_start().strip_prefix('(')?.trim_start();
        let rest = rest.strip_prefix("env!")?.trim_start().strip_prefix('(')?;
        let (var, rest) = string_literal(rest.trim_start())?;
        if var != "CARGO_MANIFEST_DIR" {
            return None;
        }
        let rest = rest.trim_start().strip_prefix(')')?.trim_start();
        let rest = rest.strip_prefix(',')?.trim_start();
        let (path, rest) = string_literal(rest)?;
        // A longer `concat!` is a macro template (the path continues), not a whole path.
        rest.trim_start().strip_prefix(')')?;
        return Some(RawInclude {
            path,
            from_manifest: true,
        });
    }
    let (path, _) = string_literal(args)?;
    Some(RawInclude {
        path,
        from_manifest: false,
    })
}

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18
/// Every include macro in `text` whose argument is a path literal, ignoring comment lines.
pub fn raw_includes(text: &str) -> Vec<RawInclude> {
    let code = code_lines(text);
    let mut found = Vec::new();
    for name in MACROS {
        for after in macro_uses(&code, name) {
            if let Some(args) = after.trim_start().strip_prefix('(') {
                found.extend(include_argument(args));
            }
        }
    }
    found.extend(path_attributes(&code));
    found
}

// frob:ticket 01M95S9F90F1Q9JT8SS9SMH9AS
/// The file of each `#[path = ".."]` module attribute in `code`: a module loaded from a path is read at compile time like an include.
fn path_attributes(code: &str) -> Vec<RawInclude> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = code[from..].find("#[path") {
        from += at + "#[path".len();
        let rest = code[from..].trim_start();
        if let Some((path, _)) = rest
            .strip_prefix('=')
            .and_then(|r| string_literal(r.trim_start()))
        {
            found.push(RawInclude {
                path,
                from_manifest: false,
            });
        }
    }
    found
}

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18
/// The pages a `rule_pages!` invocation embeds: each listed rule id, as a path under the calling crate.
pub fn rule_page_includes(text: &str) -> Vec<RawInclude> {
    let code = code_lines(text);
    let mut found = Vec::new();
    for after in macro_uses(&code, RULE_PAGES) {
        let Some(list) = after.trim_start().strip_prefix(['[', '(']) else {
            continue;
        };
        let mut rest = list;
        while let Some(quote) = rest.find(['"', ']', ')']) {
            let Some((id, tail)) = string_literal(&rest[quote..]) else {
                break;
            };
            found.push(RawInclude {
                path: format!("{RULE_PAGES_DIR}/{id}.md"),
                from_manifest: true,
            });
            rest = tail;
        }
    }
    found
}

// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
/// The files a `tutorial_topics!("<product>", "<id>", ...)` invocation embeds, as paths under the calling crate.
pub fn tutorial_topic_includes(text: &str) -> Vec<RawInclude> {
    let code = code_lines(text);
    let mut found = Vec::new();
    for after in macro_uses(&code, TUTORIAL_TOPICS) {
        let Some(list) = after.trim_start().strip_prefix(['[', '(']) else {
            continue;
        };
        let Some(quote) = list.find('"') else {
            continue;
        };
        let Some((product, mut rest)) = string_literal(&list[quote..]) else {
            continue;
        };
        while let Some(quote) = rest.find(['"', ']', ')']) {
            let Some((id, tail)) = string_literal(&rest[quote..]) else {
                break;
            };
            found.push(RawInclude {
                path: format!("{TUTORIAL_DIR}/{product}/{id}.md"),
                from_manifest: true,
            });
            rest = tail;
        }
    }
    found
}

/// `text` without its comment lines, so a macro named in prose is not read as code.
fn code_lines(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text after each use of the macro `name` (ending in `!`) in `code`, skipping longer identifiers.
fn macro_uses<'a>(code: &'a str, name: &str) -> Vec<&'a str> {
    let mut uses = Vec::new();
    let mut from = 0;
    while let Some(at) = code[from..].find(name) {
        let start = from + at;
        from = start + name.len();
        let ident_before = code[..start]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        if !ident_before {
            uses.push(&code[from..]);
        }
    }
    uses
}

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18
/// The repo-relative file `raw` reads when written in `file`, a source file of `crate_dir`.
pub fn resolve(crate_dir: &str, file: &str, raw: &RawInclude) -> String {
    if raw.from_manifest {
        return normalize_keeping_parents(crate_dir, raw.path.trim_start_matches('/'));
    }
    let dir = file.rsplit_once('/').map_or("", |(d, _)| d);
    normalize_keeping_parents(dir, &raw.path)
}

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18
/// Whether `target` is a file inside `crate_dir`.
pub fn inside(crate_dir: &str, target: &str) -> bool {
    target
        .strip_prefix(crate_dir)
        .is_some_and(|rest| rest.starts_with('/'))
}

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18
// frob:ticket 01MA4J2RV23NTF41SEQB9CG9ZH
/// Whether a crate manifest publishes to crates.io (`publish = false` or an empty list does not).
pub fn is_publishable(manifest: &toml::Table) -> bool {
    match manifest
        .get("package")
        .and_then(|p: &toml::Value| p.get("publish"))
    {
        Some(toml::Value::Boolean(false)) => false,
        Some(toml::Value::Array(registries)) => !registries.is_empty(),
        _ => true,
    }
}

/// The [`GuardError::Io`] for `source` at `path`.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
fn io_error(path: &Path, source: std::io::Error) -> GuardError {
    GuardError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// The directories of the publishable crates under `root/crates`, as sorted `crates/<name>` paths.
///
/// # Errors
/// [`GuardError`] when the crates directory or a manifest cannot be read or parsed.
// frob:ticket 01MA4J3XTHYEZYVWWA45BMM0FA
pub fn publishable_crates(root: &Path) -> Result<Vec<String>, GuardError> {
    let dir = root.join("crates");
    let mut out = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|source| io_error(&dir, source))? {
        let path = entry.map_err(|source| io_error(&dir, source))?.path();
        let manifest = path.join("Cargo.toml");
        let text = match std::fs::read_to_string(&manifest) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(io_error(&manifest, e)),
        };
        let table: toml::Table = text.parse().map_err(|source| GuardError::Parse {
            path: manifest,
            source,
        })?;
        if is_publishable(&table)
            && let Some(name) = path
                .file_name()
                .map(|n| gob_path::Shown::with_home(std::path::Path::new(n), None).to_string())
        {
            out.push(format!("crates/{name}"));
        }
    }
    out.sort();
    Ok(out)
}

/// The shipped `.rs` files of the crate at `crate_root`: `build.rs` and everything under `src`
/// except test, bench and example directories and `tests.rs` modules.
fn shipped_sources(crate_root: &Path) -> Result<Vec<PathBuf>, GuardError> {
    let mut out = Vec::new();
    let build = crate_root.join("build.rs");
    if build.is_file() {
        out.push(build);
    }
    let mut stack = vec![crate_root.join("src")];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => return Err(GuardError::Io { path: dir, source }),
        };
        for entry in entries {
            let path = entry
                .map_err(|source| GuardError::Io {
                    path: dir.clone(),
                    source,
                })?
                .path();
            let name = path
                .file_name()
                .map(|n| gob_path::Shown::with_home(std::path::Path::new(n), None).to_string())
                .unwrap_or_default();
            if path.is_dir() {
                if !TEST_DIRS.contains(&&*name) {
                    stack.push(path);
                }
            } else if path.extension().is_some_and(|e| e == "rs") && &*name != "tests.rs" {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Every non-test include of the crate `crate_dir` (`crates/<name>`), resolved against `root`.
///
/// # Errors
/// [`GuardError`] when a source file cannot be read.
pub fn crate_includes(root: &Path, crate_dir: &str) -> Result<Vec<Include>, GuardError> {
    let mut out = Vec::new();
    for path in shipped_sources(&root.join(crate_dir))? {
        let text = std::fs::read_to_string(&path).map_err(|source| GuardError::Io {
            path: path.clone(),
            source,
        })?;
        let rel = path
            .strip_prefix(root)
            .map_or_else(|_| path.clone(), Path::to_path_buf);
        let file = gob_path::forward_slashes(&rel);
        let shipped = strip_test_tail(&text);
        for raw in raw_includes(shipped)
            .into_iter()
            .chain(rule_page_includes(shipped))
            .chain(tutorial_topic_includes(shipped))
        {
            out.push(Include {
                target: resolve(crate_dir, &file, &raw),
                file: file.clone(),
            });
        }
    }
    Ok(out)
}

// frob:ticket 01M952AJ8D77AQX2TT3MHASA18
/// The report line for an include that leaves its crate.
pub fn escape_message(include: &Include) -> String {
    format!(
        "PKG001: {}: includes `{}`, outside its crate, so the packaged crate cannot build; mirror it under the crate's `embedded/` directory and include the mirror (`cargo dev gen embedded`)",
        include.file, include.target
    )
}

/// Check every publishable crate under `root`; returns the includes of each crate for reuse.
///
/// # Errors
/// [`GuardError::Escapes`] naming every include that leaves its crate (one line each), or a
/// read error.
pub fn check(root: &Path) -> Result<Vec<(String, Vec<Include>)>, GuardError> {
    let mut crates = Vec::new();
    let mut problems = Vec::new();
    for dir in publishable_crates(root)? {
        let includes = crate_includes(root, &dir)?;
        problems.extend(
            includes
                .iter()
                .filter(|i| !inside(&dir, &i.target))
                .map(escape_message),
        );
        crates.push((dir, includes));
    }
    if problems.is_empty() {
        Ok(crates)
    } else {
        tracing::error!(count = problems.len(), "includes leave their crate");
        Err(GuardError::Escapes(problems))
    }
}
