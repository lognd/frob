//! A design file (component, screen or content) that could not be read or parsed, kept as a fact so
//! SPEC001 reports it instead of the file silently dropping out of every rule's input.

// frob:ticket 01M7ETK8WHHFV8590QXMH57TRZ

use std::fmt::Display;

/// One design file that did not load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesignFileProblem {
    /// The file, relative to the project root with forward slashes.
    pub path: String,
    /// What is wrong, as the reader or parser reports it.
    pub message: String,
}

impl DesignFileProblem {
    /// A problem for `path` described by `kind` (for example "component file invalid") and `err`.
    pub fn new(path: &str, kind: &str, err: &impl Display) -> Self {
        tracing::warn!(path, %err, "{kind}");
        Self {
            path: path.to_owned(),
            message: format!("{kind}: {err}"),
        }
    }
}

/// Feed `problems` into `hasher` so a broken file changes the repo digest.
pub fn hash_problems(hasher: &mut blake3::Hasher, problems: &[DesignFileProblem]) {
    for problem in problems {
        hasher.update(problem.path.as_bytes());
        hasher.update(b"\0");
        hasher.update(problem.message.as_bytes());
        hasher.update(b"\0");
    }
}

/// Byte offset of the first line of `text` that satisfies `matches`, 0 when none does.
pub fn line_offset(text: &str, matches: impl Fn(&str) -> bool) -> usize {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        if matches(line) {
            return at;
        }
        at += line.len();
    }
    0
}

/// Feed `files` (path, text pairs) into `hasher`.
// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
pub fn hash_files<'a>(
    hasher: &mut blake3::Hasher,
    files: impl Iterator<Item = (&'a str, &'a str)>,
) {
    for (path, text) in files {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        hasher.update(text.as_bytes());
        hasher.update(b"\0");
    }
}

/// A stable digest of `files` (path, text pairs) and `problems`, for the repo digest.
pub fn fingerprint_files<'a>(
    files: impl Iterator<Item = (&'a str, &'a str)>,
    problems: &[DesignFileProblem],
) -> String {
    let mut hasher = blake3::Hasher::new();
    hash_files(&mut hasher, files);
    hash_problems(&mut hasher, problems);
    hasher.finalize().to_hex().to_string()
}

/// The entries of `dir` that satisfy `keep`, sorted; a missing or unreadable directory gives none.
// frob:ticket 01MBB3Q0MAEM6EM9QT4MXDN8DA
pub fn design_paths(
    dir: &std::path::Path,
    keep: impl Fn(&std::path::Path) -> bool,
) -> Vec<std::path::PathBuf> {
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| keep(p))
                .collect()
        })
        .unwrap_or_default();
    paths.sort();
    paths
}

/// Whether `p` names a file ending in `suffix`.
pub fn has_suffix(p: &std::path::Path, suffix: &str) -> bool {
    p.file_name()
        .is_some_and(|n| n.to_string_lossy().ends_with(suffix))
}

/// Whether `p` has the extension `ext`.
pub fn has_ext(p: &std::path::Path, ext: &str) -> bool {
    p.extension().is_some_and(|x| x == ext)
}
