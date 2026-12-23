//! `docs/README.md`: the index of every document under `docs/` with its status header.
//!
//! The status vocabulary and its parser live in [`gob_symbols::parse_header`], shared with the
//! DOC003 rule, so the index and the rule can never disagree about what a header says.

// frob:ticket 01M4H0RKJHHWWT0XC17W5JD1VG

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use gob_path::dir_of;
use gob_symbols::{DocStatus, parse_header};

use super::{cell, md_header};
use crate::files::GenFile;

/// Repository path of the generated index.
const PATH: &str = "docs/README.md";
/// The documentation directory, relative to the workspace root.
const DOCS_DIR: &str = "docs";
/// A directory with more generated pages than this is listed as one row.
const COLLAPSE_OVER: usize = 20;
/// The word shown for a document whose header has no valid status.
const NO_STATUS: &str = "invalid";

/// Why the documentation index could not be generated.
#[derive(Debug, thiserror::Error)]
pub enum DocsIndexError {
    /// A directory or document could not be read.
    #[error("read {}: {source}", gob_path::Shown::with_home(path, None))]
    Io {
        /// The path.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
}

/// One markdown document found under `docs/`.
struct Doc {
    /// Path relative to `docs/`, with forward slashes.
    rel: String,
    /// Title from the first `# ` heading, else the file name.
    title: String,
    /// The status word shown in the index.
    status: String,
    /// The owner, or a dash.
    owner: String,
}

/// The hand-written map at the top of the index: one entry point per product and per audience.
const START: &str = "## Start here

| You want | Read |
|---|---|
| the shortest path, offline, from the terminal | `frob tutorial`, `grimble tutorial` or `crunk tutorial` prints a menu of small topics, each with the exact commands to run and what to read next; every example in them is run by a test |
| to use frob | [guides/quickstart.md](guides/quickstart.md), then [guides/ticket-branch.md](guides/ticket-branch.md), [guides/hooks.md](guides/hooks.md) and [guides/coverage.md](guides/coverage.md) |
| to use grimble | [guides/grimble.md](guides/grimble.md), then the rule packs [grimble-sysdesign](packs/grimble-sysdesign.md) and [grimble-websec](packs/grimble-websec.md) |
| to use crunk | [guides/crunk-quickstart.md](guides/crunk-quickstart.md) (init, check, fix, explain, suppress, CI), then [guides/crunk.md](guides/crunk.md) for every verb; coming from the Python crunk: [migration/crunk-from-python.md](migration/crunk-from-python.md) |
| every grimble and GRL word, by concept | [reference/vocabulary.md](reference/vocabulary.md) |
| every verb, flag, config key, rule and directive | `reference/` ([cli](reference/cli/frob.md), [config](reference/config/frob.md), [rules](reference/rules/), [directives](reference/directives.md)) |
| the words frob uses | [glossary.md](glossary.md) |
| a verb the guides do not cover (baseline, train, claim, mirror, rule new, grimble vet) | [guides/less-common-verbs.md](guides/less-common-verbs.md) |
| to upgrade from frob v1 | [migration/upgrade-from-v1.md](migration/upgrade-from-v1.md) |
| to know why it is built this way | [design/README.md](design/README.md) and the [decision log](decisions/README.md) |
| to contribute, release or work as an agent | [contributing/agents.md](contributing/agents.md), [contributing/changelog-fragments.md](contributing/changelog-fragments.md), [contributing/release.md](contributing/release.md) |

";
/// The vocabulary section of the index, in the words the DOC003 rule enforces.
const VOCABULARY: &str = "Each hand-written document starts with a header block (Status, Owner, Decisions, Audience) in this vocabulary, and the DOC003 rule checks it. Write the block as one blockquote line right under the title, which renders as one compact line:

`> **Status:** current | **Owner:** frob | **Decisions:** none | **Audience:** user`

The older plain form, one `Key: value` line per key, is still read.

- `current`: decided and, where it names code, built.
- `draft`: decided or proposed but not (fully) built, or still under review.
- `superseded-by X`: replaced by the document X, which must exist.
- `historical`: kept as a record; nothing new is built from it.
- `generated`: written by a generator named on its first line and checked by `cargo dev gen --check`; it carries the generator marker instead of a header block and is never edited by hand.
";

/// The status word the index shows for a parsed header.
fn status_word(status: &Result<DocStatus, gob_symbols::StatusProblem>) -> String {
    match status {
        Ok(DocStatus::Current) => "current".to_owned(),
        Ok(DocStatus::Draft) => "draft".to_owned(),
        Ok(DocStatus::Historical) => "historical".to_owned(),
        Ok(DocStatus::Generated) => "generated".to_owned(),
        Ok(DocStatus::SupersededBy(x)) => format!("superseded-by {x}"),
        Err(_) => NO_STATUS.to_owned(),
    }
}

/// Every file under `dir`, recursively and sorted, as paths below it.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), DocsIndexError> {
    std::fs::metadata(dir).map_err(|e| io_at(dir, e))?;
    let config = gob_walk::WalkConfig {
        size_cap: u64::MAX,
        ignore_files: false,
        ..gob_walk::WalkConfig::default()
    };
    let found =
        gob_walk::walk_paths(dir, &config).map_err(|e| io_at(dir, std::io::Error::other(e)))?;
    out.extend(found.files.iter().map(|f| dir.join(&f.path)));
    Ok(())
}

/// The I/O error of reading `dir`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn io_at(dir: &Path, source: std::io::Error) -> DocsIndexError {
    DocsIndexError::Io {
        path: dir.to_path_buf(),
        source,
    }
}

/// `path` below `base` as a forward-slash string on every platform (the committed index form).
fn relative(base: &Path, path: &Path) -> String {
    gob_path::forward_slashes(path.strip_prefix(base).unwrap_or(path))
}

/// The section a document sorts under: its first path component, or the top level.
fn section_of(rel: &str) -> &str {
    rel.split_once('/').map_or("", |(first, _)| first)
}

/// The documents and the non-markdown files below `docs_dir`, apart from the index itself.
///
/// Tutorial topics (`tutorial/`) are not documents: they count with the other files.
// frob:ticket 01MA2BQZZ3Z46N4PPYCMTXPMM9
fn collect(docs_dir: &Path) -> Result<(Vec<Doc>, BTreeMap<String, usize>), DocsIndexError> {
    let mut paths = Vec::new();
    walk(docs_dir, &mut paths)?;
    let mut docs = Vec::new();
    let mut others: BTreeMap<String, usize> = BTreeMap::new();
    for path in paths {
        let rel = relative(docs_dir, &path);
        if path.extension().is_none_or(|e| e != "md") || rel.starts_with("tutorial/") {
            *others.entry(dir_of(&rel).to_owned()).or_default() += 1;
            continue;
        }
        if rel == "README.md" {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|source| DocsIndexError::Io {
            path: path.clone(),
            source,
        })?;
        let header = parse_header(&text);
        let title = header.title.clone().unwrap_or_else(|| rel.clone());
        docs.push(Doc {
            rel,
            title,
            status: status_word(&header.status),
            owner: header.owner.unwrap_or_else(|| "-".to_owned()),
        });
    }
    Ok((docs, others))
}

/// Replace each directory of more than [`COLLAPSE_OVER`] generated pages by one summary row.
fn collapse(docs: Vec<Doc>) -> Vec<Doc> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for d in docs.iter().filter(|d| d.status == "generated") {
        *counts.entry(dir_of(&d.rel).to_owned()).or_default() += 1;
    }
    let big = |d: &Doc| {
        d.status == "generated" && counts.get(dir_of(&d.rel)).copied() > Some(COLLAPSE_OVER)
    };
    let mut out: Vec<Doc> = docs.into_iter().filter(|d| !big(d)).collect();
    for (dir, n) in counts.into_iter().filter(|(_, n)| *n > COLLAPSE_OVER) {
        out.push(Doc {
            rel: format!("{dir}/"),
            title: format!("One page per entry ({n} pages)"),
            status: "generated".to_owned(),
            owner: "-".to_owned(),
        });
    }
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    out
}

/// The index page text for `docs` and the non-markdown directories `others`.
// frob:ticket 01M9631Z2F4DWH10Q0FMETMKB4
fn render(docs: Vec<Doc>, others: &BTreeMap<String, usize>) -> String {
    let mut out = md_header("docs-index");
    out.push_str("\n# Documentation index\n\n");
    out.push_str(
        "This is the one index of every document under docs/. It lists each document with the status in its header.\n\n",
    );
    out.push_str(START);
    out.push_str(VOCABULARY);
    let mut sections: BTreeMap<String, Vec<Doc>> = BTreeMap::new();
    for d in collapse(docs) {
        sections
            .entry(section_of(d.rel.trim_end_matches('/')).to_owned())
            .or_default()
            .push(d);
    }
    for (section, rows) in &sections {
        let name = if section.is_empty() {
            "top level"
        } else {
            section
        };
        write!(
            out,
            "\n## {name}\n\n| Document | Title | Status | Owner |\n|---|---|---|---|\n"
        )
        .ok();
        for d in rows {
            writeln!(
                out,
                "| [{rel}]({rel}) | {} | {} | {} |",
                cell(&d.title),
                cell(&d.status),
                cell(&d.owner),
                rel = d.rel
            )
            .ok();
        }
    }
    if !others.is_empty() {
        out.push_str("\n## Supporting files\n\n");
        for (dir, n) in others {
            let (label, link) = if dir.is_empty() {
                ("docs/".to_owned(), "./".to_owned())
            } else {
                (format!("{dir}/"), format!("{dir}/"))
            };
            writeln!(
                out,
                "- [{label}]({link}): {n} files that are not documents."
            )
            .ok();
        }
    }
    out
}

/// The index page under the standard generated marker, read from the `docs/` tree below `root`.
///
/// # Errors
/// [`DocsIndexError`] when the tree cannot be read.
pub fn generate(root: &Path) -> Result<Vec<GenFile>, DocsIndexError> {
    tracing::debug!(path = PATH, "rendering documentation index");
    let (docs, others) = collect(&root.join(DOCS_DIR))?;
    tracing::info!(documents = docs.len(), "indexed documents");
    Ok(vec![GenFile {
        path: PATH.to_owned(),
        content: render(docs, &others),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // frob:ticket 01M9NZQD5VFGQDK2JVY970QXDT
    // frob:tests crates/gob-dev/src/render/docs_index.rs::generate
    fn lists_each_document_with_its_status_under_a_valid_marker() {
        let dir = tempfile::tempdir().expect("tempdir");
        let docs = dir.path().join(DOCS_DIR).join("design");
        std::fs::create_dir_all(&docs).expect("mkdir");
        std::fs::write(docs.join("a.md"), "# Alpha\n\nStatus: draft\nOwner: frob\n").expect("a");
        std::fs::write(docs.join("b.md"), "# Beta\n\nno header\n").expect("b");
        std::fs::write(
            docs.join("c.md"),
            "# Gamma\n\n> **Status:** current | **Owner:** gob | **Decisions:** none\n",
        )
        .expect("c");
        let files = generate(dir.path()).expect("generate");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, PATH);
        let text = &files[0].content;
        assert!(text.contains("| Alpha | draft | frob |"), "{text}");
        assert!(text.contains("| Gamma | current | gob |"), "{text}");
        assert!(text.contains("| Beta | invalid | - |"), "{text}");
        assert!(text.contains("## Start here"), "{text}");
        assert_eq!(crate::files::marker_problem(text), None);
    }

    #[cfg(windows)]
    #[test]
    // frob:tests crates/gob-dev/src/render/docs_index.rs::relative
    fn relative_uses_forward_slashes_even_for_backslash_separators() {
        let rel = relative(Path::new("docs"), Path::new("docs/crunk\\README.md"));
        assert_eq!(rel, "crunk/README.md");
        assert_eq!(dir_of(&rel), "crunk");
        assert_eq!(section_of(&rel), "crunk");
    }
}
