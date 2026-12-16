//! Test scope: which Rust code is test code, decided from what cargo and rustc compile.
//!
//! A unit is [`Class::Test`] iff it is decided that no product compilation contains it; every
//! other unit, including every one that cannot be decided, is [`Class::Prod`]
//! (docs/design/grimble/test-scope.md section 3). Directory, file and function names are never
//! inputs. The inputs are the cargo targets (from the manifests, or from `cargo metadata` when
//! given), the module trees from each target root (`mod`, `#[path]`, `include!`), `cfg`
//! predicates evaluated with `test` false, and dependency edges by kind.
//!
//! Product packages: every package that can be published or has a `bin`, `cdylib` or `staticlib`
//! target, and every package one of them reaches through a normal or build dependency. Their
//! `lib`, `proc-macro`, `bin`, `cdylib`, `staticlib` and build-script roots are product roots;
//! `test`, `bench` and `example` roots, and every root of any other package, are test roots.
//!
//! [`classify`] is pure: it reads only the texts it is given.

// frob:ticket 01MA0G55APP2PBADSJV1707WNY

mod cfg;
mod facts;
mod targets;
mod walk;

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

pub use targets::{DepKind, Dependency, Package, Target, TargetKind, packages_from_metadata};

use facts::NoteKind;
use targets::{Resolvers, add_resolvers, is_rust_file, package_of};
use walk::{Reach, Walker};

/// The class of a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    /// Some product compilation contains it, or that could not be ruled out.
    Prod,
    /// It is decided that no product compilation contains it.
    Test,
}

/// Why a file or item is `prod` only because its class could not be decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UndecidedReason {
    /// No target's module tree reaches the file (a macro may declare its module).
    Unreached,
    /// Product code of the file's package has a module edge that could not be followed (a
    /// computed `#[path]` or `include!`, a macro that may expand to one, or a syntax error) in this file.
    PackageTainted(String),
    /// The package's `Cargo.toml` is not valid TOML.
    ManifestUnreadable,
    /// `cargo metadata` and the manifest reading disagree on the package's targets.
    MetadataDisagrees,
    /// An attribute that looks like a test attribute but is not a pinned one (an attribute macro may emit anything).
    TestAttrLookalike(String),
    /// A `cfg` or `cfg_attr` predicate that is not understood.
    CfgNotUnderstood,
    /// A module edge names this file, which is not in the input.
    MissingFile(String),
}

/// One undecided place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Undecided {
    /// The file, repo-relative.
    pub path: String,
    /// The byte offset in the file, for an item-level reason.
    pub offset: Option<usize>,
    /// Why.
    pub reason: UndecidedReason,
}

/// The class of one file and the ranges of its test-gated items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileScope {
    /// The class of the file as a whole.
    pub class: Class,
    /// Byte ranges of the outermost test-gated items of a `prod` file (attributes included).
    pub test_ranges: Vec<Range<usize>>,
}

/// What [`classify`] reads.
#[derive(Debug, Clone, Copy)]
pub struct ScopeInput<'a> {
    /// Every `.rs` file and `Cargo.toml` of the tree: repo-relative path (forward slashes) to text.
    pub files: &'a BTreeMap<String, String>,
    /// The packages from `cargo metadata` ([`packages_from_metadata`]), the authority when given.
    pub metadata: Option<&'a [Package]>,
    /// Attribute macro paths pinned as expanding to `#[test]` (`tokio::test`); any other test-like attribute is `prod`.
    pub test_attr_macros: &'a [String],
}

/// The class of every Rust file and item of one input.
#[derive(Debug, Clone, Default)]
pub struct ScopeMap {
    files: BTreeMap<String, FileScope>,
    undecided: Vec<Undecided>,
}

impl ScopeMap {
    /// The class of file `path` as a whole; `Prod` for a file not classified.
    pub fn file_class(&self, path: &str) -> Class {
        self.files.get(path).map_or(Class::Prod, |f| f.class)
    }

    /// The class of the unit at byte `offset` of file `path`.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    pub fn class_at(&self, path: &str, offset: usize) -> Class {
        match self.files.get(path) {
            Some(f) if f.class == Class::Test => Class::Test,
            Some(f) if f.test_ranges.iter().any(|r| r.contains(&offset)) => Class::Test,
            _ => Class::Prod,
        }
    }

    /// Every classified file.
    pub fn files(&self) -> &BTreeMap<String, FileScope> {
        &self.files
    }

    /// Every place that is `prod` only because it could not be decided.
    pub fn undecided(&self) -> &[Undecided] {
        &self.undecided
    }
}

/// The packages of the input and what is not known about them.
#[derive(Debug, Default)]
struct Packages {
    list: Vec<Package>,
    /// Package directories that cannot place any file in `test`, with the reason.
    undecided: BTreeMap<String, UndecidedReason>,
    /// A manifest could not be read, so no dependency edge set is complete.
    deps_unknown: bool,
}

/// True for a `Cargo.toml` path.
fn is_manifest(path: &str) -> bool {
    path == "Cargo.toml" || path.ends_with("/Cargo.toml")
}

/// The packages of the input: from the manifests, overridden by `cargo metadata` when given.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn read_packages(input: &ScopeInput<'_>) -> Packages {
    let mut out = Packages::default();
    let mut tables = Vec::new();
    for (path, text) in input.files.iter().filter(|(p, _)| is_manifest(p)) {
        let dir = gob_path::dir_of(path).to_owned();
        if let Ok(t) = text.parse::<toml::Table>() {
            tables.push((dir, t));
        } else {
            out.undecided
                .insert(dir, UndecidedReason::ManifestUnreadable);
            out.deps_unknown = true;
        }
    }
    let mut resolvers = Resolvers::default();
    for (dir, t) in &tables {
        add_resolvers(dir, t, &mut resolvers);
    }
    let files: BTreeSet<&str> = input.files.keys().map(String::as_str).collect();
    out.list = tables
        .iter()
        .filter_map(|(dir, t)| package_of(dir, t, &files, &resolvers))
        .collect();
    if let Some(meta) = input.metadata {
        merge_metadata(&mut out, meta);
    }
    out
}

/// Replaces each manifest-read package with its `cargo metadata` entry, noting a disagreement on targets.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn merge_metadata(packages: &mut Packages, meta: &[Package]) {
    for m in meta {
        match packages.list.iter_mut().find(|p| p.dir == m.dir) {
            Some(p) => {
                if p.targets != m.targets {
                    packages
                        .undecided
                        .insert(m.dir.clone(), UndecidedReason::MetadataDisagrees);
                }
                *p = m.clone();
            }
            None => packages.list.push(m.clone()),
        }
    }
}

/// The directories of the product packages.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn product_packages(packages: &Packages) -> BTreeSet<String> {
    let shipped = |p: &Package| {
        packages.deps_unknown
            || p.publish
            || p.targets
                .iter()
                .any(|t| matches!(t.kind, TargetKind::Bin | TargetKind::Cdylib))
    };
    let mut product: BTreeSet<String> = packages
        .list
        .iter()
        .filter(|p| shipped(p))
        .map(|p| p.dir.clone())
        .collect();
    let mut stack: Vec<String> = product.iter().cloned().collect();
    while let Some(dir) = stack.pop() {
        let Some(p) = packages.list.iter().find(|p| p.dir == dir) else {
            continue;
        };
        for d in p.deps.iter().filter(|d| d.kind != DepKind::Dev) {
            if product.insert(d.dir.clone()) {
                stack.push(d.dir.clone());
            }
        }
    }
    product
}

/// Walks every target root of every package.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn walk_roots<'a>(input: &ScopeInput<'a>, packages: &Packages) -> Walker<'a> {
    let product = product_packages(packages);
    let mut walker = Walker::new(input.files, input.test_attr_macros);
    for p in &packages.list {
        let shipped = product.contains(&p.dir);
        for t in &p.targets {
            walker.walk(&t.root, shipped && !t.kind.is_test_kind());
        }
    }
    walker
}

/// The package directory owning `file`: the deepest package directory above it.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn owner<'p>(file: &str, dirs: &'p BTreeSet<String>) -> Option<&'p str> {
    dirs.iter()
        .filter(|d| d.is_empty() || file.starts_with(&format!("{d}/")))
        .max_by_key(|d| d.len())
        .map(String::as_str)
}

/// The undecided reason of every package directory, the taints included.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn package_reasons(
    packages: &Packages,
    reach: &Reach,
    dirs: &BTreeSet<String>,
) -> BTreeMap<String, UndecidedReason> {
    let mut out = packages.undecided.clone();
    for t in &reach.tainted {
        if let Some(d) = owner(t, dirs) {
            out.entry(d.to_owned())
                .or_insert_with(|| UndecidedReason::PackageTainted(t.clone()));
        }
    }
    out
}

/// The class of file `path` and, when it is `prod` for want of a decision, why.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn file_class(
    path: &str,
    reach: &Reach,
    pkg_reason: Option<&UndecidedReason>,
) -> (Class, Option<UndecidedReason>) {
    if reach.prod.contains(path) {
        return (Class::Prod, None);
    }
    if !reach.test.contains(path) {
        return (Class::Prod, Some(UndecidedReason::Unreached));
    }
    match pkg_reason {
        Some(r) => (Class::Prod, Some(r.clone())),
        None => (Class::Test, None),
    }
}

/// The undecided entry of one item-level note.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn note_entry(path: &str, offset: usize, kind: &NoteKind) -> Undecided {
    let reason = match kind {
        NoteKind::TestAttrLookalike(p) => UndecidedReason::TestAttrLookalike(p.clone()),
        NoteKind::CfgNotUnderstood => UndecidedReason::CfgNotUnderstood,
    };
    Undecided {
        path: path.to_owned(),
        offset: Some(offset),
        reason,
    }
}

/// The scope of one `.rs` file and its undecided entries; `pkg_reason` is its package's.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn scope_of(
    path: &str,
    len: usize,
    walker: &mut Walker<'_>,
    pkg_reason: Option<&UndecidedReason>,
) -> (FileScope, Vec<Undecided>) {
    let (mut class, why) = file_class(path, &walker.reach, pkg_reason);
    let mut undecided: Vec<Undecided> = why
        .into_iter()
        .map(|reason| Undecided {
            path: path.to_owned(),
            offset: None,
            reason,
        })
        .collect();
    let facts = walker.facts(path);
    if facts.gated.iter().any(|r| r.start == 0 && r.end >= len) {
        class = Class::Test;
    }
    let mut test_ranges = Vec::new();
    if class == Class::Prod {
        undecided.extend(facts.notes.iter().map(|(o, k)| note_entry(path, *o, k)));
        test_ranges.clone_from(&facts.gated);
    }
    (FileScope { class, test_ranges }, undecided)
}

/// Classifies every Rust file and item of `input` (fail closed: anything undecided is `prod`).
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub fn classify(input: &ScopeInput<'_>) -> ScopeMap {
    let packages = read_packages(input);
    let mut walker = walk_roots(input, &packages);
    let dirs: BTreeSet<String> = packages.list.iter().map(|p| p.dir.clone()).collect();
    let reasons = package_reasons(&packages, &walker.reach, &dirs);
    let mut map = ScopeMap::default();
    for (path, text) in input.files.iter().filter(|(p, _)| is_rust_file(p)) {
        let pkg_reason = owner(path, &dirs).and_then(|d| reasons.get(d));
        let (scope, undecided) = scope_of(path, text.len(), &mut walker, pkg_reason);
        map.files.insert(path.clone(), scope);
        map.undecided.extend(undecided);
    }
    map.undecided.extend(
        walker
            .reach
            .missing
            .iter()
            .map(|(from, missing)| Undecided {
                path: from.clone(),
                offset: None,
                reason: UndecidedReason::MissingFile(missing.clone()),
            }),
    );
    map
}
