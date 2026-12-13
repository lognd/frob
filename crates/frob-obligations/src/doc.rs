//! DOC001 (undocumented public items) and DOC002 (broken markdown links).

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use gob_languages::{
    Language, ParseLimits, ParseResult, markdown_link_destinations, parse, rust_attributes,
};
use gob_rules::Finding;
use gob_symbols::{
    FacetDigest, SymbolGraph, SymbolKind, Target, extract_file, is_csharp_path, is_python_path,
    slugify,
};
use gob_text::{FileId, Span};
use gob_walk::{Digest, FileEntry, LanguageHint};

use crate::legacy::{Doc001, Doc002};
use crate::todo::range;
use crate::util::finding;

// frob:ticket 01M9A2G514XZ6949TXZXBAJQB2
/// The start offsets of the items a parsed `#[doc = ".."]` or `#[doc(hidden)]` attribute guards in Rust `text`.
///
/// Read from the parse tree, so a multi-line or `cfg_attr`-wrapped attribute counts and a
/// `#[doc(hidden)]` inside a string does not. `#[doc(alias = ..)]` and `#[doc(inline)]` document nothing.
fn documented_item_starts(text: &str) -> HashSet<usize> {
    let ParseResult::Parsed(tree) = parse(Language::Rust, text, &ParseLimits::default()) else {
        return HashSet::new();
    };
    rust_attributes(&tree)
        .into_iter()
        .filter(|a| a.path == "doc" && (a.has_value || a.args.iter().any(|x| x == "hidden")))
        .filter_map(|a| a.item_start)
        .collect()
}

/// True for a Python dunder name (`__init__`), which DOC001 does not ask to be documented.
fn is_dunder(name: &str) -> bool {
    name.len() > 4 && name.starts_with("__") && name.ends_with("__")
}

// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
// frob:ticket 01M43CVMKVBZ2WDZHJ3TCKEFKF
// frob:ticket 01M5F1GJ558PJREF77B1769XWM
/// DOC001 over one Rust, Python or C# file: public items of `graph` whose doc facet is empty.
///
/// C# `///` XML doc comments (summary, param, returns, `<inheritdoc/>`) fill the doc facet.
/// Namespaces (and modules) are skipped: C# cannot attach an XML doc comment to a namespace.
pub(crate) fn doc001(graph: &SymbolGraph, file: FileId, path: &str, text: &str) -> Vec<Finding> {
    let python = is_python_path(path);
    let supported =
        python || is_csharp_path(path) || Language::detect(path) == Some(Language::Rust);
    if !supported || gob_symbols::is_test_path(path) {
        return Vec::new();
    }
    let empty = FacetDigest::of(b"");
    let mut out = Vec::new();
    let mut documented: Option<HashSet<usize>> = None;
    for rec in graph.public_api() {
        if rec.symref.path() != path
            || matches!(rec.kind, SymbolKind::Module | SymbolKind::Namespace)
            || rec.implements.is_some()
            || rec.digests.doc != empty
        {
            continue;
        }
        if python && rec.symref.name().is_some_and(is_dunder) {
            continue;
        }
        let start = usize::try_from(u32::from(rec.span.start())).unwrap_or(usize::MAX);
        if !python
            && documented
                .get_or_insert_with(|| documented_item_starts(text))
                .contains(&start)
        {
            continue;
        }
        tracing::debug!(symref = %rec.symref, "undocumented public item");
        out.push(finding(
            &Doc001,
            Some(Span::new(file, rec.span)),
            format!(
                "public {} `{}` has no doc comment",
                format!("{:?}", rec.kind).to_lowercase(),
                rec.symref
            ),
            &rec.symref.to_string(),
        ));
    }
    out
}

/// True when `dest` starts with a URL scheme (`https:`, `mailto:`) or `//`.
fn is_external(dest: &str) -> bool {
    if dest.starts_with("//") {
        return true;
    }
    let Some((scheme, _)) = dest.split_once(':') else {
        return false;
    };
    scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
}

/// `base_dir` joined with `rel`, normalized; `None` when it escapes the root.
fn resolve(base_dir: &Path, rel: &str) -> Option<PathBuf> {
    let start = match rel.strip_prefix('/') {
        Some(root_rel) => Path::new(root_rel).to_path_buf(),
        None => base_dir.join(rel),
    };
    start
        .components()
        .try_fold(PathBuf::new(), |mut acc, comp| {
            match comp {
                Component::Normal(p) => acc.push(p),
                Component::ParentDir if !acc.pop() => return None,
                _ => {}
            }
            Some(acc)
        })
}

// frob:ticket 01M9PGVCC857XK3PDJDYS6Q03V
/// The `id` and `name` values of the `<a ..>` tags in `text`: explicit anchors a link may target.
fn html_anchor_ids(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<a ") {
        rest = &rest[i + 3..];
        let tag = rest.split('>').next().unwrap_or("");
        for attr in ["id", "name"] {
            let needle = format!("{attr}=\"");
            let mut from = 0;
            while let Some(p) = tag[from..].find(&needle) {
                let at = from + p;
                let boundary = at == 0 || tag.as_bytes()[at - 1].is_ascii_whitespace();
                let start = at + needle.len();
                if let (true, Some(len)) = (boundary, tag[start..].find('"')) {
                    out.push(tag[start..start + len].to_owned());
                }
                from = start;
            }
        }
    }
    out
}

// frob:ticket 01M9PGVCC857XK3PDJDYS6Q03V
/// Heading slugs of markdown `text` at `path`, plus its explicit `<a id="..">` anchors.
fn heading_slugs(path: &str, text: &str) -> HashSet<String> {
    let entry = FileEntry {
        path: path.to_owned(),
        size: text.len() as u64,
        digest: Digest::of(text.as_bytes()),
        language: LanguageHint::from_path(path),
    };
    extract_file(&entry, text)
        .symbols
        .into_iter()
        .filter_map(|s| match s.symref.target() {
            Target::Anchor(slug) => Some(slug.clone()),
            _ => None,
        })
        .chain(html_anchor_ids(text))
        .collect()
}

/// Lazily loaded heading slugs of markdown files, keyed by repo-relative path.
struct Anchors<'a> {
    root: &'a Path,
    own_path: &'a str,
    own_text: &'a str,
    cache: HashMap<String, Option<HashSet<String>>>,
}

impl Anchors<'_> {
    /// True when markdown file `path` has a heading whose slug is `slug`; unreadable files count as present.
    fn has(&mut self, path: &str, slug: &str) -> bool {
        let (root, own_path, own_text) = (self.root, self.own_path, self.own_text);
        let slugs = self.cache.entry(path.to_owned()).or_insert_with(|| {
            if path == own_path {
                return Some(heading_slugs(path, own_text));
            }
            gob_symbols::read_manifest_under(root, path)
                .ok()
                .map(|t| heading_slugs(path, &t))
        });
        slugs.as_ref().is_none_or(|s| s.contains(slug))
    }
}

/// True for markdown paths.
fn is_markdown(path: &str) -> bool {
    Language::detect(path) == Some(Language::Markdown)
}

// frob:ticket 01M3Z712ZXXKVJYREYG65P3P35
/// DOC002 over one markdown file: relative links whose target or anchor does not exist.
pub(crate) fn doc002(root: &Path, file: FileId, path: &str, text: &str) -> Vec<Finding> {
    if !is_markdown(path) {
        return Vec::new();
    }
    let base_dir = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
    let mut anchors = Anchors {
        root,
        own_path: path,
        own_text: text,
        cache: HashMap::new(),
    };
    let mut out = Vec::new();
    let ParseResult::Parsed(tree) = parse(Language::Markdown, text, &ParseLimits::default()) else {
        tracing::warn!(path, "markdown not parsed; DOC002 skipped");
        return out;
    };
    for r in markdown_link_destinations(&tree) {
        let dest = &text[r.clone()];
        if let Some(msg) = check_link(root, base_dir, path, dest, &mut anchors) {
            out.push(finding(
                &Doc002,
                Some(Span::new(file, range(r.start, r.len()))),
                msg,
                &format!("{path}->{dest}"),
            ));
        }
    }
    out
}

/// The problem with link `dest` written in `path`, or `None` when it is fine.
fn check_link(
    root: &Path,
    base_dir: &Path,
    path: &str,
    dest: &str,
    anchors: &mut Anchors<'_>,
) -> Option<String> {
    if is_external(dest) {
        return None;
    }
    let no_query = dest.split('?').next().unwrap_or(dest);
    let (target, anchor) = match no_query.split_once('#') {
        Some((t, a)) => (t, Some(a)),
        None => (no_query, None),
    };
    let resolved = if target.is_empty() {
        PathBuf::from(path)
    } else if let Some(p) = resolve(base_dir, target) {
        p
    } else {
        return Some(format!("link target `{target}` leaves the repository"));
    };
    let rel = gob_path::forward_slashes(&resolved);
    if !target.is_empty() && !root.join(&resolved).exists() {
        return Some(with_moved(
            format!("link target `{target}` does not exist"),
            root,
            &rel,
            None,
        ));
    }
    let anchor = anchor.filter(|a| !a.is_empty())?;
    if !is_markdown(&rel) {
        return None;
    }
    let slug = slugify(anchor);
    if anchors.has(&rel, &slug) {
        None
    } else {
        Some(with_moved(
            format!("link anchor `#{anchor}` matches no heading of `{rel}`"),
            root,
            &rel,
            Some(anchor),
        ))
    }
}

// frob:ticket 01M4H0WXVXJ18DX9SVX6EHT0AD
/// `msg`, plus where `docs/MOVED.toml` says `rel` (and `anchor`) went, when it knows.
fn with_moved(msg: String, root: &Path, rel: &str, anchor: Option<&str>) -> String {
    let locator = anchor.map(|a| gob_text::Locator::Anchor(a.to_owned()));
    match frob_doc::MovedMap::load(root).hint(rel, locator.as_ref()) {
        Some(hint) => format!("{msg}; {hint}"),
        None => msg,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9PGVCC857XK3PDJDYS6Q03V
    // frob:tests crates/frob-obligations/src/doc.rs::heading_slugs
    #[test]
    fn explicit_html_anchors_count_as_link_targets() {
        let text = "# Title\n\n| <a id=\"d56\"></a>D56 | x |\n<a name=\"old\" href=\"#x\">y</a>\n<a href=\"#xid=\"z\"></a>\n";
        let s = heading_slugs("a.md", text);
        assert!(s.contains("d56") && s.contains("old") && s.contains("title"));
        assert!(!s.contains("z"));
    }

    #[test]
    fn destinations_and_schemes() {
        assert!(is_external("https://a.b") && is_external("mailto:a@b"));
        assert!(!is_external("a/b.md") && !is_external("#frag"));
    }

    #[test]
    fn resolve_normalizes_and_rejects_escape() {
        assert_eq!(
            resolve(Path::new("docs"), "../a/./b.md"),
            Some(PathBuf::from("a/b.md"))
        );
        assert_eq!(resolve(Path::new("docs"), "../../x"), None);
        assert_eq!(
            resolve(Path::new("docs"), "/top.md"),
            Some(PathBuf::from("top.md"))
        );
    }
}
