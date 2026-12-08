//! Every rule id a document names has a rule page, is a GRL pack rule, or is a listed non-rule id.
//!
//! The pages under `docs/reference/rules/` are generated from the rule declarations, and the GRL
//! packs under `packs/` hold their rules as `.grl` files. A design or guide page that names an id
//! with neither is naming something that does not exist yet (planned), no longer exists (retired),
//! is a family range bound (reserved), or is a code of another system (mapped). Those ids are
//! listed in `docs_rule_ids.allow` with their category and where the document says so; the list
//! may only shrink: an entry whose page now exists, or that no document names, is an error.
// frob:ticket 01M9BEDTRQHT2STKFMCT5GM83Q

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The listed non-rule ids: `ID|category|where it is explained`.
const ALLOW: &str = include_str!("docs_rule_ids.allow");

/// The repository root (two levels above this crate).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every file with extension `ext` below `dir`, sorted.
fn files_below(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            files_below(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

/// The file stems of the generated rule pages.
fn page_ids() -> BTreeSet<String> {
    let mut files = Vec::new();
    files_below(&repo_root().join("docs/reference/rules"), "md", &mut files);
    files
        .iter()
        .filter_map(|f| f.file_stem())
        .map(|s| gob_path::Shown::with_home(Path::new(s), None).to_string())
        .collect()
}

/// The id after `rule ` on the first matching line of a `.grl` source.
fn grl_rule_id(source: &str) -> Option<String> {
    source
        .lines()
        .find_map(|l| l.strip_prefix("rule "))
        .and_then(|rest| rest.split_whitespace().next())
        .map(str::to_owned)
}

/// The ids of the GRL pack rules (`packs/**/*.grl`).
fn pack_ids() -> BTreeSet<String> {
    let mut files = Vec::new();
    files_below(&repo_root().join("packs"), "grl", &mut files);
    files
        .iter()
        .filter_map(|f| std::fs::read_to_string(f).ok())
        .filter_map(|s| grl_rule_id(&s))
        .collect()
}

/// The family prefix of an id-shaped word (`A11Y` of `A11Y102`), or `None` when `word` is not a prefix plus 3 digits.
fn family_of(word: &str) -> Option<&str> {
    let split = word.len().checked_sub(3)?;
    let (prefix, digits) = (word.get(..split)?, word.get(split..)?);
    let shaped = (2..=12).contains(&prefix.len())
        && prefix.ends_with(|c: char| c.is_ascii_uppercase())
        && prefix.starts_with(|c: char| c.is_ascii_uppercase())
        && prefix
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && digits.chars().all(|c| c.is_ascii_digit());
    shaped.then_some(prefix)
}

/// The id-shaped words of `text`, with their 1-based line numbers.
fn id_words(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let words = line.split(|c: char| !c.is_ascii_alphanumeric());
        out.extend(
            words
                .filter(|w| family_of(w).is_some())
                .map(|w| (i + 1, w.to_owned())),
        );
    }
    out
}

/// The pages whose rule ids are checked: every hand-written document under `docs/`.
fn doc_pages() -> Vec<PathBuf> {
    let mut files = Vec::new();
    files_below(&repo_root().join("docs"), "md", &mut files);
    files.push(repo_root().join("README.md"));
    files
        .into_iter()
        .filter(|f| {
            let rel = f.strip_prefix(repo_root()).unwrap_or(f);
            let rel = gob_path::Shown::of(rel).to_string().replace('\\', "/");
            !rel.starts_with("docs/reference/") && rel != "docs/decisions/README.md"
        })
        .collect()
}

/// Id to the first `file:line` that names it, over `pages`, for ids of a known family.
fn named_ids(families: &BTreeSet<String>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for file in doc_pages() {
        let text = std::fs::read_to_string(&file).expect("read doc page");
        let rel = file.strip_prefix(repo_root()).unwrap_or(&file);
        let rel = gob_path::Shown::of(rel).to_string().replace('\\', "/");
        for (line, id) in id_words(&text) {
            let family = family_of(&id).unwrap_or_default().to_owned();
            if families.contains(&family) {
                out.entry(id).or_insert_with(|| format!("{rel}:{line}"));
            }
        }
    }
    out
}

/// The families of the ids that exist (page or pack rule).
fn families(existing: &BTreeSet<String>) -> BTreeSet<String> {
    existing
        .iter()
        .filter_map(|id| family_of(id).map(str::to_owned))
        .collect()
}

/// The allowlist as id to its `category|where` text.
fn allowed() -> BTreeMap<String, String> {
    ALLOW
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('|'))
        .map(|(id, rest)| (id.to_owned(), rest.to_owned()))
        .collect()
}

/// The categories an allowlist entry may carry.
const CATEGORIES: [&str; 5] = ["planned", "retired", "reserved", "diagnostic", "mapped"];

/// Every named id has a page or pack rule, or is on the allowlist.
// frob:tests crates/gob-dev/src/render/rules.rs::generate
#[test]
fn every_named_rule_id_exists_or_is_listed() {
    let mut existing = page_ids();
    existing.extend(pack_ids());
    let named = named_ids(&families(&existing));
    let allow = allowed();
    let missing: Vec<String> = named
        .iter()
        .filter(|(id, _)| !existing.contains(*id) && !allow.contains_key(*id))
        .map(|(id, at)| format!("{at}: {id} has no rule page and is not in docs_rule_ids.allow"))
        .collect();
    assert!(
        missing.is_empty(),
        "document the id as planned/retired/reserved/diagnostic/mapped in docs_rule_ids.allow (with a ticket for planned ids), or write its rule page:\n{}",
        missing.join("\n")
    );
}

/// An allowlist entry whose page now exists, or that no document names, must leave the list.
// frob:tests crates/gob-dev/src/render/rules.rs::generate
#[test]
fn the_rule_id_allowlist_only_shrinks() {
    let mut existing = page_ids();
    existing.extend(pack_ids());
    let named = named_ids(&families(&existing));
    let stale: Vec<String> = allowed()
        .keys()
        .filter(|id| existing.contains(*id) || !named.contains_key(*id))
        .map(|id| format!("{id}: now has a page, or no document names it; delete the entry"))
        .collect();
    assert!(stale.is_empty(), "{}", stale.join("\n"));
}

/// Every GRL pack rule is named by some document (the packs have no generated rule pages).
// frob:tests crates/frob/tests/siblings/docs_rule_ids.rs::pack_ids
#[test]
fn every_pack_rule_is_documented() {
    let mut named = BTreeSet::new();
    for file in doc_pages() {
        let text = std::fs::read_to_string(&file).expect("read doc page");
        named.extend(id_words(&text).into_iter().map(|(_, id)| id));
    }
    let silent: Vec<String> = pack_ids()
        .into_iter()
        .filter(|id| !named.contains(id))
        .collect();
    assert!(
        silent.is_empty(),
        "pack rules no document names: {silent:?}"
    );
}

/// Every allowlist entry carries a known category and a pointer.
#[test]
fn allowlist_entries_have_a_category_and_a_pointer() {
    for (id, rest) in allowed() {
        let (category, pointer) = rest.split_once('|').unwrap_or((rest.as_str(), ""));
        assert!(
            CATEGORIES.contains(&category),
            "{id}: unknown category `{category}`"
        );
        assert!(
            !pointer.trim().is_empty(),
            "{id}: says nothing about where it is explained"
        );
    }
}

/// The id scan finds shaped words only.
#[test]
fn the_id_scan_reads_shaped_words_only() {
    let words: Vec<String> = id_words(
        "see PLAN011, and `A11Y102`; not abc123 or XY12 or ABCDEFGHIJKLMNOP123 or ABC1234",
    )
    .into_iter()
    .map(|(_, w)| w)
    .collect();
    assert_eq!(words, ["PLAN011", "A11Y102"]);
}
