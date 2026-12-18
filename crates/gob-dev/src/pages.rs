//! `cargo dev pages`: the read-only report of the design page register (work-truth.md slice W2).
//!
//! `docs/design/pages.toml` lists every page under `docs/design/` with its kind, owner and status.
//! The report compares the register with the files and with each page's header: `WORK020` for a
//! page the register does not list, a row with no file, a duplicate id, an audit page that still
//! sits in `design/`, and a header status that disagrees with the row. Nothing here blocks: the
//! run prints the findings and succeeds. `WORK021` (an open question past its age limit) needs the
//! `open` clause of slice W9 and has nothing to read yet.

// frob:ticket 01MA4C4TRWFJAX0SK67A8S2DC5

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use gob_symbols::{DocStatus, parse_header};
use serde::Deserialize;

/// Repository path of the register.
pub const REGISTER: &str = "docs/design/pages.toml";
/// The directory the register covers.
const DESIGN_DIR: &str = "docs/design";

/// Why the report could not be built.
#[derive(Debug, thiserror::Error)]
pub enum PagesError {
    /// A file or directory could not be read.
    #[error("read {}: {source}", gob_path::Shown::with_home(path, None))]
    Io {
        /// The path.
        path: PathBuf,
        /// Underlying error.
        source: std::io::Error,
    },
    /// The register is not valid TOML of the expected shape.
    #[error("{REGISTER}: {0}")]
    Parse(String),
}

/// What a page is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A reference page or an index.
    Reference,
    /// A design under discussion or built.
    Design,
    /// A list of recommendations; belongs in `docs/audits/`.
    Audit,
    /// A pilot write-up.
    Pilot,
}

/// One row of the register.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    /// Stable id (the path below `docs/design/` without `.md`).
    pub id: String,
    /// Path below `docs/design/`, forward slashes.
    pub path: String,
    /// What the page is for.
    pub kind: Kind,
    /// The owning product, as the header says.
    pub owner: String,
    /// The header status word: `current`, `draft`, `historical` or `superseded-by X`.
    pub status: String,
    /// Pages this one replaces.
    #[serde(default)]
    pub supersedes: Vec<String>,
    /// Facts this page defines (WORK022 reads them later).
    #[serde(default)]
    pub home_of: Vec<String>,
}

/// The register file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Register {
    /// The rows.
    #[serde(default)]
    page: Vec<Page>,
}

/// One finding of the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The rule id.
    pub code: &'static str,
    /// The page path below `docs/design/`.
    pub page: String,
    /// What is wrong and what fixes it.
    pub message: String,
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}: {}", self.code, self.page, self.message)
    }
}

/// The status word of a parsed header, in the register's vocabulary.
fn status_word(text: &str) -> String {
    match parse_header(text).status {
        Ok(DocStatus::Current) => "current".to_owned(),
        Ok(DocStatus::Draft) => "draft".to_owned(),
        Ok(DocStatus::Historical) => "historical".to_owned(),
        Ok(DocStatus::Generated) => "generated".to_owned(),
        Ok(DocStatus::SupersededBy(x)) => format!("superseded-by {x}"),
        Err(_) => "invalid".to_owned(),
    }
}

/// Parse the register text.
///
/// # Errors
/// [`PagesError::Parse`] when the text is not a register.
pub fn parse_register(text: &str) -> Result<Vec<Page>, PagesError> {
    toml::from_str::<Register>(text)
        .map(|r| r.page)
        .map_err(|e| PagesError::Parse(e.to_string()))
}

/// The findings for `register` against `files` (path below `docs/design/` to file text).
#[must_use]
pub fn findings(register: &[Page], files: &BTreeMap<String, String>) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut seen: BTreeMap<&str, &Page> = BTreeMap::new();
    for page in register {
        if seen.insert(page.id.as_str(), page).is_some() {
            out.push(Finding {
                code: "WORK020",
                page: page.path.clone(),
                message: format!("the register lists id `{}` twice", page.id),
            });
        }
        let Some(text) = files.get(&page.path) else {
            out.push(Finding {
                code: "WORK020",
                page: page.path.clone(),
                message: "the register lists this page but no such file exists".to_owned(),
            });
            continue;
        };
        let header = status_word(text);
        if header == "invalid" {
            out.push(Finding {
                code: "WORK020",
                page: page.path.clone(),
                message: "the header has no valid Status; add the header block (DOC003)".to_owned(),
            });
        } else if header != page.status {
            out.push(Finding {
                code: "WORK020",
                page: page.path.clone(),
                message: format!(
                    "the header says `{header}` and the register says `{}`; make them agree",
                    page.status
                ),
            });
        }
        if page.kind == Kind::Audit {
            out.push(Finding {
                code: "WORK020",
                page: page.path.clone(),
                message: "an audit page belongs in docs/audits/, not docs/design/".to_owned(),
            });
        }
    }
    for path in files.keys() {
        if !register.iter().any(|p| &p.path == path) {
            out.push(Finding {
                code: "WORK020",
                page: path.clone(),
                message: format!(
                    "not in {REGISTER}; add a row for it in the commit that writes it"
                ),
            });
        }
    }
    out.sort_by(|a, b| a.page.cmp(&b.page).then_with(|| a.message.cmp(&b.message)));
    out
}

/// Every markdown file below `dir`, keyed by its forward-slash path below `dir`.
fn read_pages(dir: &Path) -> Result<BTreeMap<String, String>, PagesError> {
    let io = |path: &Path, source| PagesError::Io {
        path: path.to_path_buf(),
        source,
    };
    let config = gob_walk::WalkConfig {
        size_cap: u64::MAX,
        ignore_files: false,
        ..gob_walk::WalkConfig::default()
    };
    let found =
        gob_walk::walk_paths(dir, &config).map_err(|e| io(dir, std::io::Error::other(e)))?;
    let mut files = BTreeMap::new();
    for f in &found.files {
        let rel = Path::new(&f.path);
        if rel.extension().is_none_or(|e| e != "md") {
            continue;
        }
        let full = dir.join(&f.path);
        let text = std::fs::read_to_string(&full).map_err(|e| io(&full, e))?;
        files.insert(gob_path::forward_slashes(rel), text);
    }
    Ok(files)
}

/// Build the report for the workspace at `root`.
///
/// # Errors
/// [`PagesError`] when the register or a page cannot be read or parsed.
pub fn report(root: &Path) -> Result<Vec<Finding>, PagesError> {
    let reg_path = root.join(REGISTER);
    let text = std::fs::read_to_string(&reg_path).map_err(|source| PagesError::Io {
        path: reg_path,
        source,
    })?;
    let register = parse_register(&text)?;
    let files = read_pages(&root.join(DESIGN_DIR))?;
    Ok(findings(&register, &files))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(path: &str, kind: &str, status: &str) -> String {
        format!(
            "[[page]]\nid = \"{path}\"\npath = \"{path}\"\nkind = \"{kind}\"\nowner = \"grimble\"\nstatus = \"{status}\"\n"
        )
    }

    fn doc(status: &str) -> String {
        format!(
            "# T\n\n> **Status:** {status} | **Owner:** grimble | **Decisions:** none | **Audience:** contributor\n"
        )
    }

    #[test]
    fn clean_register_has_no_findings() {
        let reg = parse_register(&page("a.md", "design", "draft")).unwrap();
        let files = BTreeMap::from([("a.md".to_owned(), doc("draft"))]);
        assert!(findings(&reg, &files).is_empty());
    }

    #[test]
    fn unregistered_missing_mismatch_and_audit_are_reported() {
        let text = [
            page("gone.md", "design", "draft"),
            page("moved.md", "design", "draft"),
            page("audit.md", "audit", "draft"),
        ]
        .join("\n");
        let reg = parse_register(&text).unwrap();
        let files = BTreeMap::from([
            ("moved.md".to_owned(), doc("current")),
            ("audit.md".to_owned(), doc("draft")),
            ("new.md".to_owned(), doc("draft")),
        ]);
        let got: Vec<String> = findings(&reg, &files)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(got.len(), 4, "{got:#?}");
        assert!(
            got.iter()
                .any(|l| l.contains("audit.md") && l.contains("docs/audits"))
        );
        assert!(
            got.iter()
                .any(|l| l.contains("gone.md") && l.contains("no such file"))
        );
        assert!(
            got.iter()
                .any(|l| l.contains("moved.md") && l.contains("`current`"))
        );
        assert!(
            got.iter()
                .any(|l| l.contains("new.md") && l.contains("not in"))
        );
    }

    #[test]
    fn duplicate_ids_and_unknown_keys_are_refused() {
        let reg = parse_register(&format!(
            "{}\n{}",
            page("a.md", "design", "draft"),
            page("a.md", "design", "draft")
        ))
        .unwrap();
        let files = BTreeMap::from([("a.md".to_owned(), doc("draft"))]);
        assert!(
            findings(&reg, &files)
                .iter()
                .any(|f| f.message.contains("twice"))
        );
        assert!(parse_register("[[page]]\nbogus = 1\n").is_err());
    }

    // frob:ticket 01MA4EWRTV2GTTP7PZETJVKM2E
    #[test]
    fn report_reads_the_register_and_the_pages_from_disk() {
        let root = tempfile::tempdir().unwrap();
        let design = root.path().join(DESIGN_DIR);
        std::fs::create_dir_all(&design).unwrap();
        std::fs::write(root.path().join(REGISTER), page("a.md", "design", "draft")).unwrap();
        std::fs::write(design.join("a.md"), doc("draft")).unwrap();
        std::fs::write(design.join("new.md"), doc("draft")).unwrap();
        let got = report(root.path()).unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].page.contains("new.md") && got[0].message.contains("not in"));
        let empty = tempfile::tempdir().unwrap();
        assert!(matches!(report(empty.path()), Err(PagesError::Io { .. })));
    }
}
