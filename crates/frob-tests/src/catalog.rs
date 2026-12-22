//! What counts as a test, which package owns it and what nextest calls it.
//!
//! # The `#[test]` heuristic
//!
//! The symbol graph records no attributes. With the file text at hand
//! ([`is_test_fn`] given `Some(text)`) the text is parsed and a function is a test when a parsed
//! attribute guarding it (one line or split over several, bare or inside `cfg_attr`) has a last path
//! segment of `test`, `rstest` or `test_case` (`#[test]`, `#[tokio::test(..)]`,
//! `#[rstest]`); `#[cfg(test)]` is not one, and `#[test]` in a string or comment is not an attribute.
//! Without text (the `None` form, used
//! by [`crate::test001`]) the fallback is naming:
//! a free function inside a module called `tests`, or any free function in a
//! file under a `tests/` directory. The fallback over-approximates helpers in
//! `tests/`; selecting a helper only adds a filter that matches nothing.

use gob_languages::{
    Language, ParseLimits, ParseResult, is_rust_test_attr, parse, rust_attributes,
};
use gob_path::Shown;
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gob_symbols::{SymbolKind, SymbolRecord, Target};

/// Directories whose files are crate roots of their own (no module prefix).
const ROOT_DIRS: &[&str] = &["tests", "benches", "examples"];

type StartCache = Option<(u64, Arc<HashSet<usize>>)>;

thread_local! {
    /// The test-item start offsets of the last file text asked about, keyed by a hash of the text.
    static TEST_STARTS: RefCell<StartCache> = const { RefCell::new(None) };
}

// frob:ticket 01M9A2G4BDNM3ZEW6SXY69PG51
/// The start offsets of the items in Rust `text` that carry a parsed test attribute.
///
/// Read from the parse tree, so an attribute split over lines or wrapped in `cfg_attr` counts, and
/// `#[test]` inside a string or a comment does not. The last file is cached: `is_test_fn` runs per symbol.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn test_item_starts(text: &str) -> Arc<HashSet<usize>> {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let key = hasher.finish();
    if let Some(hit) = cached_test_starts(key) {
        return hit;
    }
    let starts = Arc::new(parse_test_starts(text));
    TEST_STARTS.with(|c| *c.borrow_mut() = Some((key, Arc::clone(&starts))));
    starts
}

/// The cached test starts of the last file, when its text hashed to `key`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn cached_test_starts(key: u64) -> Option<Arc<HashSet<usize>>> {
    TEST_STARTS.with(|c| {
        c.borrow()
            .as_ref()
            .filter(|(k, _)| *k == key)
            .map(|(_, v)| Arc::clone(v))
    })
}

/// The start offsets of the test-attributed items of Rust `text`; empty when it does not parse.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn parse_test_starts(text: &str) -> HashSet<usize> {
    match parse(Language::Rust, text, &ParseLimits::default()) {
        ParseResult::Parsed(tree) => rust_attributes(&tree)
            .into_iter()
            .filter(is_rust_test_attr)
            .filter_map(|a| a.item_start)
            .collect(),
        ParseResult::Unresolved(_) => HashSet::new(),
    }
}

// frob:ticket 01M9AEK1Q5QH1G8S6WTSS778GB
// frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
/// True when `rec` is a test function; see the module docs for the heuristic.
pub fn is_test_fn(rec: &SymbolRecord, text: Option<&str>) -> bool {
    // frob:ticket 01M43A5DJT8XBQYEK36F0KSGKF
    if gob_symbols::is_python_path(rec.symref.path()) {
        return gob_symbols::is_python_test_fn(rec);
    }
    if gob_symbols::is_csharp_path(rec.symref.path()) {
        // frob:ticket 01M44YQV7C3FYXB3QH20R4E5N8
        return match text {
            Some(text) => gob_symbols::is_csharp_test_fn(rec, text),
            None => {
                rec.kind == SymbolKind::Method
                    && gob_symbols::is_csharp_test_file(rec.symref.path())
            }
        };
    }
    if gob_symbols::is_c_path(rec.symref.path()) || gob_symbols::is_cpp_path(rec.symref.path()) {
        // frob:ticket 01MAF11MTW7KYTHK9ZEX4Y02DJ
        return match text {
            Some(text) => gob_symbols::is_c_test_fn(rec, text),
            None => {
                rec.kind == SymbolKind::Function && gob_symbols::is_c_test_file(rec.symref.path())
            }
        };
    }
    if gob_symbols::is_typescript_path(rec.symref.path()) {
        // frob:ticket 01M4828JB2S4JZY2QRB97A7SXX
        return gob_symbols::is_typescript_test_fn(rec);
    }
    if rec.kind != SymbolKind::Function || !matches!(rec.symref.target(), Target::Symbol(_)) {
        return false;
    }
    let Some(text) = text else {
        let segs = rec.symref.segments();
        let in_tests_mod = segs.len() >= 2 && segs[..segs.len() - 1].iter().any(|s| s == "tests");
        return in_tests_mod || gob_symbols::is_test_path(rec.symref.path());
    };
    let start = usize::try_from(u32::from(rec.span.start())).unwrap_or(usize::MAX);
    test_item_starts(text).contains(&start)
}

// frob:ticket 01M44YQV7C3FYXB3QH20R4E5N8
/// The C# test `rec` is (id `Namespace.Type.Method`, framework, `PlayMode` capability), read from the file `text`.
pub fn csharp_test(rec: &SymbolRecord, text: &str) -> Option<gob_symbols::CsharpTest> {
    gob_symbols::csharp_test(rec, text)
}

/// The module path of a source file inside its package (`src/a/b.rs` is `a::b`; crate roots are empty).
pub fn module_prefix(path_in_package: &Path) -> Vec<String> {
    let comps: Vec<String> = path_in_package
        .components()
        .map(|c| Shown::with_home(std::path::Path::new(c.as_os_str()), None).to_string())
        .collect();
    let Some((first, rest)) = comps.split_first() else {
        return Vec::new();
    };
    if ROOT_DIRS.contains(&first.as_str()) {
        return Vec::new();
    }
    let rest = if first == "src" { rest } else { &comps[..] };
    if rest.first().is_some_and(|s| s == "bin") {
        return Vec::new();
    }
    let mut out: Vec<String> = rest.to_vec();
    if let Some(last) = out.pop() {
        let stem = last.strip_suffix(".rs").unwrap_or(&last);
        if !matches!(stem, "lib" | "main" | "mod") {
            out.push(stem.to_owned());
        }
    }
    out
}

/// Maps repo-relative files to the Cargo package that owns them.
#[derive(Debug)]
pub struct Packages {
    root: PathBuf,
    cache: HashMap<PathBuf, Option<(String, PathBuf)>>,
}

impl Packages {
    /// A resolver for the work tree at `root`.
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            cache: HashMap::new(),
        }
    }

    /// The package name and the file's path relative to the package directory.
    pub fn owner(&mut self, file: &str) -> Option<(String, PathBuf)> {
        let mut dir = Path::new(file).parent().map(Path::to_path_buf);
        while let Some(d) = dir {
            if let Some((name, pkg_dir)) = self.package_at(&d) {
                let rel = Path::new(file).strip_prefix(&pkg_dir).ok()?.to_path_buf();
                return Some((name, rel));
            }
            dir = d.parent().map(Path::to_path_buf);
        }
        None
    }

    // frob:ticket 01M4CTTRCCJMVJDYVEJZWTT8J3
    /// The repo-relative directory cargo must run in for the package owning `file`: the nearest enclosing `[workspace]` root, else the package directory (empty at the repository root).
    pub fn cargo_root(&mut self, file: &str) -> Option<PathBuf> {
        let mut dir = Path::new(file).parent().map(Path::to_path_buf);
        let pkg_dir = loop {
            let d = dir?;
            if let Some((_, pkg_dir)) = self.package_at(&d) {
                break pkg_dir;
            }
            dir = d.parent().map(Path::to_path_buf);
        };
        let workspace = pkg_dir.ancestors().find(|a| {
            std::fs::read_to_string(self.root.join(a).join("Cargo.toml"))
                .ok()
                .and_then(|t| t.parse::<toml::Table>().ok())
                .is_some_and(|t| t.contains_key("workspace"))
        });
        Some(workspace.map_or_else(|| pkg_dir.clone(), Path::to_path_buf))
    }

    fn package_at(&mut self, dir: &Path) -> Option<(String, PathBuf)> {
        if let Some(hit) = self.cache.get(dir) {
            return hit.clone();
        }
        let manifest = self.root.join(dir).join("Cargo.toml");
        let found = std::fs::read_to_string(&manifest)
            .ok()
            .and_then(|t| t.parse::<toml::Table>().ok())
            .and_then(|t| {
                t.get("package")?
                    .get("name")?
                    .as_str()
                    .map(|n| (n.to_owned(), dir.to_path_buf()))
            });
        tracing::trace!(manifest = %Shown::of(&manifest), found = ?found, "package lookup");
        self.cache.insert(dir.to_path_buf(), found.clone());
        found
    }
}

/// The nextest test name of `rec` inside a package (`tests::doubles`, or `integration_quad`).
pub fn test_name(rec: &SymbolRecord, path_in_package: &Path) -> String {
    let mut parts = module_prefix(path_in_package);
    parts.extend(rec.symref.segments().iter().cloned());
    parts.join("::")
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9XB2863HCWJNWZBCAJWVT6H
    // frob:tests crates/frob-tests/src/catalog.rs::is_test_fn
    #[test]
    fn every_test_attribute_form_is_a_test_item() {
        let text = "#[test]\nfn a() {}\n#[tokio::test]\nasync fn b() {}\n#[rstest]\nfn c() {}\n#[cfg(test)]\nmod m {}\n#[test]\n#[ignore]\nfn d() {}\n#[ignore]\nfn e() {}\n";
        let starts = test_item_starts(text);
        let at = |needle: &str| starts.contains(&text.find(needle).unwrap());
        for yes in ["fn a", "async fn b", "fn c", "mod m", "fn d"] {
            assert!(at(yes), "{yes}");
        }
        assert!(!at("fn e"));
    }

    // frob:ticket 01M9A2G4BDNM3ZEW6SXY69PG51
    // frob:tests crates/frob-tests/src/catalog.rs::is_test_fn
    #[test]
    fn test_items_are_found_from_the_parsed_attribute() {
        let text = "#[tokio::test(\n    flavor = \"x\"\n)]\nasync fn split() {}\n\n#[cfg_attr(all(), test)]\nfn wrapped() {}\n\n// #[test]\nfn commented() {}\n\nconst S: &str = \"#[test]\";\nfn stringy() {}\n\n#[cfg(test)]\nfn only_cfg() {}\n";
        let starts = test_item_starts(text);
        let at = |needle: &str| starts.contains(&text.find(needle).unwrap());
        assert!(at("async fn split"));
        assert!(at("fn wrapped"));
        assert!(!at("fn commented"));
        assert!(!at("fn stringy"));
        assert!(at("fn only_cfg"));
    }

    #[test]
    fn module_prefixes_follow_cargo_layout() {
        let p = |s: &str| module_prefix(Path::new(s));
        assert!(p("src/lib.rs").is_empty());
        assert!(p("src/main.rs").is_empty());
        assert_eq!(p("src/a/b.rs"), ["a", "b"]);
        assert_eq!(p("src/a/mod.rs"), ["a"]);
        assert!(p("tests/it.rs").is_empty());
        assert!(p("src/bin/tool.rs").is_empty());
    }

    #[test]
    // frob:ticket 01M4828JB2S4JZY2QRB97A7SXX
    // frob:tests crates/frob-tests/src/catalog.rs::is_test_fn
    fn typescript_test_units_are_tests() {
        use gob_walk::{Digest, FileEntry, LanguageHint};
        let src = "describe('x', () => { it('adds', () => {}); });\nfunction helper() {}\n";
        let path = "src/a.test.ts";
        let entry = FileEntry {
            path: path.to_owned(),
            size: src.len() as u64,
            digest: Digest::of(src.as_bytes()),
            language: LanguageHint::from_path(path),
        };
        let file = gob_symbols::extract_file(&entry, src);
        let tests: Vec<String> = file
            .symbols
            .iter()
            .filter(|r| is_test_fn(r, None))
            .map(|r| r.symref.to_string())
            .collect();
        assert_eq!(
            tests,
            ["src/a.test.ts::suite$x", "src/a.test.ts::suite$x.test$adds"]
        );
        assert!(gob_symbols::is_test_path(path));
    }
}
