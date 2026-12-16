//! `REL004`: a version literal of one of our products in hand-written docs is stale or unmarked.
//!
//! A literal of a product of this repository (`frob 0.533.4`, a tag form, or after a lead-in such
//! as "the current release is") in a doc listed by `[release] version_docs` must carry a trailing
//! HTML comment on the same line: `<!-- version: current -->` or `<!-- version: past -->`. A
//! `current` literal that differs from the workspace version is an Error; an unmarked literal that
//! differs is Unresolved (not gating). `frob release cut` rewrites the `current` literals ([`rewrite_docs`])
//! in the cut commit. Literals are found by `gob-version`; generated pages, `CHANGELOG.md` and
//! `docs/decisions` are exempt.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};

use gob_rules::{Finding, RuleDecl, RuleId, Severity};
use gob_version::Found;

use crate::rules::rel004::Rel004;

/// The product names whose version literals the rule governs.
const PRODUCTS: [&str; 3] = ["frob", "grimble", "crunk"];

/// Phrases that introduce a version literal as the release of this repository.
const LEAD_INS: [&str; 6] = [
    "current release is",
    "latest release is",
    "current version is",
    "latest version is",
    "release is",
    "released as",
];

/// Path prefixes that are exempt (the changelog and decision records are history).
const EXEMPT: [&str; 2] = ["CHANGELOG.md", "docs/decisions"];

/// The marker on a literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Must equal the workspace version; `release cut` rewrites it.
    Current,
    /// A historical version; never checked.
    Past,
}

/// A version literal of one of our products in a doc.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Literal {
    /// 1-based line.
    pub line: usize,
    /// Byte range of the literal in the doc.
    pub span: std::ops::Range<usize>,
    /// The literal as written.
    pub raw: String,
    /// Its marker, when it has one.
    pub mark: Option<Mark>,
}

/// What [`evaluate`] found.
#[derive(Debug, Clone, Default)]
pub struct Evaluation {
    /// `REL004` findings.
    pub findings: Vec<Finding>,
    /// Docs examined.
    pub subjects: usize,
}

fn rule_id() -> RuleId {
    Rel004::DEF
        .id
        .parse()
        .unwrap_or_else(|e| unreachable!("declaration validates the id: {e}"))
}

/// Whether `f` names one of our products, by tag form, preceding word or lead-in on its line.
fn is_ours(text: &str, f: &Found) -> bool {
    let v = &f.version;
    let product = |w: &str| PRODUCTS.contains(&w.to_ascii_lowercase().as_str());
    if v.product.as_deref().is_some_and(product) || f.preceding_word.as_deref().is_some_and(product)
    {
        return true;
    }
    let line_start = text[..v.span.start].rfind('\n').map_or(0, |i| i + 1);
    let before = text[line_start..v.span.start]
        .trim_end_matches([' ', '\t', '`', '*', '"', '\''])
        .to_ascii_lowercase();
    LEAD_INS.iter().any(|l| before.ends_with(l))
}

/// The marker after a literal ending at `end`, on the same line and before `limit`.
fn mark_after(text: &str, end: usize, limit: usize) -> Option<Mark> {
    let line_end = text[end..].find('\n').map_or(text.len(), |i| end + i);
    let rest = &text[end..line_end.min(limit).max(end)];
    let at = rest.find("<!--")?;
    let inner = rest[at + 4..].split("-->").next()?;
    match inner.trim().strip_prefix("version:")?.trim() {
        "current" => Some(Mark::Current),
        "past" => Some(Mark::Past),
        _ => None,
    }
}

/// Every version literal of our products in `text`, with its marker.
#[must_use]
// frob:ticket 01M9XHNSFKVP8V0MJJMJ6XEGHN
pub fn literals(text: &str) -> Vec<Literal> {
    let found = gob_version::scan(text);
    let mut out = Vec::new();
    for (i, f) in found.iter().enumerate() {
        if !is_ours(text, f) {
            continue;
        }
        let span = f.version.span.clone();
        let limit = found
            .get(i + 1)
            .map_or(text.len(), |n| n.version.span.start);
        out.push(Literal {
            line: text[..span.start].matches('\n').count() + 1,
            raw: f.version.raw.clone(),
            mark: mark_after(text, span.end, limit),
            span,
        });
    }
    out
}

/// Whether the doc is generated (its first line says so) and so exempt.
fn generated(text: &str) -> bool {
    text.lines()
        .next()
        .is_some_and(|l| l.contains("GENERATED") || l.contains("@generated"))
}

/// The literal's version text without any tag or `v` prefix.
fn bare(raw: &str) -> &str {
    let start = raw.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
    &raw[start..]
}

/// The workspace version from `<root>/Cargo.toml` `[workspace.package] version`, when readable.
#[must_use]
pub fn workspace_version(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join("Cargo.toml")).ok()?;
    let table = text.parse::<toml::Table>().ok()?;
    table
        .get("workspace")?
        .get("package")?
        .get("version")?
        .as_str()
        .map(str::to_owned)
}

// frob:ticket 01M9Z3DYQDY8WP9SEW130QG5QF
// frob:ticket 01M9ZC22W1GBJ7JC7MQ79RYNFF
/// Every `.md` file (symlinked ones included) under `dir`; an unreadable directory is an `Err`, never a silent skip.
fn walk_md(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let config = gob_walk::WalkConfig::source_scan(&[]);
    let walked = gob_walk::walk_paths_strict(dir, &config, None)
        .map_err(|e| format!("{}: {e}", gob_path::Shown::of(dir)))?;
    let paths = walked
        .files
        .iter()
        .map(|f| &f.path)
        .chain(&walked.symlinks)
        .filter(|p| Path::new(p).extension().is_some_and(|e| e == "md"));
    out.extend(paths.map(|p| dir.join(p)));
    Ok(())
}

// frob:ticket 01M9ZC22W1GBJ7JC7MQ79RYNFF
/// The configured doc entries expanded to `.md` files under `root`, minus the exempt paths, and the walk errors.
fn doc_files(root: &Path, entries: &[String]) -> (Vec<PathBuf>, Vec<String>) {
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for e in entries {
        let p = root.join(e);
        if p.is_dir() {
            if let Err(err) = walk_md(&p, &mut out) {
                errors.push(err);
            }
        } else if p.is_file() {
            out.push(p);
        }
    }
    out.retain(|p| {
        let rel = rel_of(root, p);
        !EXEMPT
            .iter()
            .any(|x| rel == *x || rel.starts_with(&format!("{x}/")))
    });
    (out, errors)
}

fn rel_of(root: &Path, p: &Path) -> String {
    crate::pathtext::rel_text(root, p)
}

/// The configured `[release] version_docs`, or the default.
fn configured(root: &Path) -> Vec<String> {
    match gob_config::load::<crate::config::ReleaseConfig>(root, "frob") {
        Ok(c) => c.value.version_docs,
        Err(err) => {
            tracing::warn!(%err, "REL004: [release] unreadable; using the default version_docs");
            vec!["README.md".to_owned()]
        }
    }
}

fn same(raw: &str, workspace: &str) -> bool {
    match (gob_version::parse(bare(raw)), gob_version::parse(workspace)) {
        (Ok(a), Ok(b)) => a.cmp_precedence(&b) == Ordering::Equal,
        _ => false,
    }
}

/// Check the configured docs of the repository at `root` against its workspace version.
#[must_use]
// frob:ticket 01M9XHNSFKVP8V0MJJMJ6XEGHN
pub fn evaluate(root: &Path) -> Evaluation {
    let Some(workspace) = workspace_version(root) else {
        tracing::info!("REL004: no workspace version; nothing to compare");
        return Evaluation::default();
    };
    let (files, walk_errors) = doc_files(root, &configured(root));
    let mut findings = Vec::new();
    for err in &walk_errors {
        findings.push(Finding::new(
            rule_id(),
            Severity::Unresolved,
            None,
            format!("REL004: cannot list a configured version doc directory, so its docs are unchecked: {err}"),
            &format!("walk:{err}"),
        ));
    }
    for path in &files {
        let Ok(text) = std::fs::read_to_string(path) else {
            tracing::warn!(path = %gob_path::Shown::of(path), "REL004: doc unreadable; skipped");
            continue;
        };
        if generated(&text) {
            continue;
        }
        let rel = rel_of(root, path);
        for l in literals(&text) {
            if l.mark == Some(Mark::Past) || same(&l.raw, &workspace) {
                continue;
            }
            let (sev, what) = if l.mark == Some(Mark::Current) {
                (
                    Severity::Error,
                    "is marked `current` but the workspace version is",
                )
            } else {
                (
                    Severity::Unresolved,
                    "is not the workspace version and is not marked; mark it `<!-- version: past -->` or `<!-- version: current -->`; the workspace version is",
                )
            };
            findings.push(Finding::new(
                rule_id(),
                sev,
                None,
                format!(
                    "REL004: {rel}:{} version {} {what} {workspace}; `frob release cut` rewrites `current` literals",
                    l.line, l.raw
                ),
                &format!("{rel}:{}:{}", l.line, l.raw),
            ));
        }
    }
    tracing::info!(
        subjects = files.len(),
        findings = findings.len(),
        "REL004 evaluated"
    );
    Evaluation {
        findings,
        subjects: files.len(),
    }
}

/// `text` with every `current`-marked literal replaced by `version`, or `None` when none changes.
///
/// A tag or `v` prefix is kept (`frob-v0.533.4` becomes `frob-v<version>`).
#[must_use]
// frob:ticket 01M9XHNSFKVP8V0MJJMJ6XEGHN
pub fn rewrite_current(text: &str, version: &str) -> Option<String> {
    let mut out = text.to_owned();
    let mut changed = false;
    for l in literals(text).into_iter().rev() {
        if l.mark != Some(Mark::Current) || bare(&l.raw) == version {
            continue;
        }
        let digits = l.span.start + (l.raw.len() - bare(&l.raw).len());
        out.replace_range(digits..l.span.end, version);
        changed = true;
    }
    changed.then_some(out)
}

/// The doc files under `root` whose `current` literal differs from `version`, each with its rewritten text.
///
/// # Errors
/// A message when the configured docs cannot be listed.
fn planned_rewrites(root: &Path, version: &str) -> Result<Vec<(PathBuf, String)>, String> {
    let (files, walk_errors) = doc_files(root, &configured(root));
    if let Some(err) = walk_errors.first() {
        return Err(format!("cannot list version docs: {err}"));
    }
    Ok(files
        .into_iter()
        .filter_map(|path| {
            let text = std::fs::read_to_string(&path).ok()?;
            let new = rewrite_current(&text, version).filter(|_| !generated(&text))?;
            Some((path, new))
        })
        .collect())
}

/// Rewrite the `current` literals of the configured docs under `root` to `version`; the paths changed, relative to `root`.
///
/// # Errors
/// A message naming the doc that could not be written.
// frob:ticket 01M9XHNSFKVP8V0MJJMJ6XEGHN
pub fn rewrite_docs(root: &Path, version: &str) -> Result<Vec<String>, String> {
    let mut changed = Vec::new();
    for (path, new) in planned_rewrites(root, version)? {
        std::fs::write(&path, new)
            .map_err(|e| format!("write {}: {e}", gob_path::Shown::of(&path)))?;
        changed.push(rel_of(root, &path));
    }
    tracing::info!(
        files = changed.len(),
        version,
        "REL004 current literals rewritten"
    );
    Ok(changed)
}

/// Why the rule does not apply: the repository has no workspace version.
#[must_use]
pub fn not_applicable(root: &Path) -> Option<String> {
    workspace_version(root)
        .is_none()
        .then(|| "Cargo.toml declares no [workspace.package] version".to_owned())
}
