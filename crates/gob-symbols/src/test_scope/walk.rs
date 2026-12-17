//! The module trees of a set of crate roots: which files each compilation contains.
//!
//! From each target root the walk follows `mod x;` (default file, `#[path]` and every
//! `cfg_attr(.., path = ..)` alternative) and `include!`, the way rustc resolves them. A file is
//! product-reached when some product root reaches it through edges that are compiled with `test`
//! false; every other reached file is test-reached. A computed path, a file with syntax errors or a
//! macro that may expand to an edge, met in product code, taints the file (its package then
//! cannot place any file in `test`).

// frob:ticket 01MA0G55APP2PBADSJV1707WNY

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use gob_path::{dir_of, normalize};

use super::cfg::is_test_gated;
use super::facts::{Edge, EdgeTarget, FileFacts, InlineSeg, PathSpec, file_facts};

/// Where a module's files live: `mod x;` resolves under `mod_dir`, `#[path]` under `path_base`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Ctx {
    pub file: String,
    pub mod_dir: String,
    pub path_base: String,
}

impl Ctx {
    /// The context of a crate root, a `mod.rs` or a `#[path]` file: children resolve beside it.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    pub(crate) fn owned(file: &str) -> Self {
        let dir = dir_of(file).to_owned();
        Self {
            file: file.to_owned(),
            mod_dir: dir.clone(),
            path_base: dir,
        }
    }
}

/// How one edge resolves in a context.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Resolved {
    Child(Ctx),
    /// A path not known statically (computed, absolute, or climbing out of the tree).
    Computed,
    /// The file the edge names is not in the input.
    Missing(String),
}

/// `rel` joined under directory `base`; `None` when absolute or climbing above the top.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn join(base: &str, rel: &str) -> Option<String> {
    if rel.starts_with('/') || rel.contains(':') || rel.contains('\\') {
        return None;
    }
    normalize(base, rel)
}

/// The module directory after the inline modules `inline`; `None` when one has a computed path.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn inline_dir(ctx: &Ctx, inline: &[InlineSeg]) -> Option<(String, String)> {
    let (mut mod_dir, mut path_base) = (ctx.mod_dir.clone(), ctx.path_base.clone());
    for seg in inline {
        let d = match seg {
            InlineSeg::Name(n) => join(&mod_dir, n)?,
            InlineSeg::Path(PathSpec::Literal(p)) => join(&mod_dir, p)?,
            InlineSeg::Path(_) => return None,
        };
        mod_dir.clone_from(&d);
        path_base = d;
    }
    Some((mod_dir, path_base))
}

/// Where `edge`, met in a file with context `ctx`, leads; `exists` says whether a file is in the input.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn resolve(ctx: &Ctx, edge: &Edge, exists: &dyn Fn(&str) -> bool) -> Resolved {
    let Some((mod_dir, path_base)) = inline_dir(ctx, &edge.inline) else {
        return Resolved::Computed;
    };
    let found = |file: String| {
        if exists(&file) {
            Resolved::Child(Ctx::owned(&file))
        } else {
            Resolved::Missing(file)
        }
    };
    match &edge.target {
        EdgeTarget::Mod {
            name,
            path: PathSpec::Default,
        } => default_mod(&mod_dir, name, exists),
        EdgeTarget::Mod {
            path: PathSpec::Literal(p),
            ..
        } => join(&path_base, p).map_or(Resolved::Computed, found),
        EdgeTarget::Include(PathSpec::Literal(p)) => match join(dir_of(&ctx.file), p) {
            Some(file) if exists(&file) => Resolved::Child(Ctx {
                file,
                mod_dir,
                path_base,
            }),
            Some(file) => Resolved::Missing(file),
            None => Resolved::Computed,
        },
        EdgeTarget::Mod {
            path: PathSpec::Computed,
            ..
        }
        | EdgeTarget::Include(_) => Resolved::Computed,
    }
}

/// `mod name;` with no path: `name.rs` (its children under `name/`) or `name/mod.rs`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn default_mod(mod_dir: &str, name: &str, exists: &dyn Fn(&str) -> bool) -> Resolved {
    let name = name.strip_prefix("r#").unwrap_or(name);
    let (Some(flat), Some(nested)) = (
        join(mod_dir, &format!("{name}.rs")),
        join(mod_dir, &format!("{name}/mod.rs")),
    ) else {
        return Resolved::Computed;
    };
    if exists(&flat) {
        return Resolved::Child(Ctx {
            file: flat,
            mod_dir: join(mod_dir, name).unwrap_or_default(),
            path_base: mod_dir.to_owned(),
        });
    }
    if exists(&nested) {
        return Resolved::Child(Ctx::owned(&nested));
    }
    Resolved::Missing(flat)
}

/// What the walks found.
#[derive(Debug, Default)]
pub(crate) struct Reach {
    /// Files some product root reaches through edges compiled with `test` false.
    pub prod: BTreeSet<String>,
    /// Files reached any other way.
    pub test: BTreeSet<String>,
    /// Product-reached files whose edges could not all be followed.
    pub tainted: BTreeSet<String>,
    /// `(from, missing file)` for edges naming a file not in the input.
    pub missing: Vec<(String, String)>,
}

/// Walks module trees over the files of one input.
pub(crate) struct Walker<'a> {
    files: &'a BTreeMap<String, String>,
    known: &'a [String],
    facts: HashMap<String, Rc<FileFacts>>,
    seen: HashSet<(Ctx, bool)>,
    pub reach: Reach,
}

impl<'a> Walker<'a> {
    /// A walker over `files` (repo-relative path to text); `known` as for [`file_facts`].
    pub(crate) fn new(files: &'a BTreeMap<String, String>, known: &'a [String]) -> Self {
        Self {
            files,
            known,
            facts: HashMap::new(),
            seen: HashSet::new(),
            reach: Reach::default(),
        }
    }

    /// The facts of `file`, parsed once.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    pub(crate) fn facts(&mut self, file: &str) -> Rc<FileFacts> {
        if let Some(f) = self.facts.get(file) {
            return Rc::clone(f);
        }
        let text = self.files.get(file).map_or("", String::as_str);
        let f = Rc::new(file_facts(text, self.known));
        self.facts.insert(file.to_owned(), Rc::clone(&f));
        f
    }

    /// Walks the module tree of the crate root `root`; `product` when it is a product root.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    pub(crate) fn walk(&mut self, root: &str, product: bool) {
        if !self.files.contains_key(root) {
            self.reach.missing.push((root.to_owned(), root.to_owned()));
            return;
        }
        let mut stack = vec![(Ctx::owned(root), !product)];
        while let Some((ctx, in_test)) = stack.pop() {
            if !self.seen.insert((ctx.clone(), in_test)) {
                continue;
            }
            let set = if in_test {
                &mut self.reach.test
            } else {
                &mut self.reach.prod
            };
            set.insert(ctx.file.clone());
            self.step(&ctx, in_test, &mut stack);
        }
    }

    /// Pushes the children of `ctx` onto `stack`, tainting it when product code hides an edge.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn step(&mut self, ctx: &Ctx, in_test: bool, stack: &mut Vec<(Ctx, bool)>) {
        let facts = self.facts(&ctx.file);
        if !in_test && (facts.degraded || facts.macro_edges) {
            self.reach.tainted.insert(ctx.file.clone());
        }
        let files = self.files;
        let exists = |f: &str| files.contains_key(f);
        for edge in &facts.edges {
            let child_test = in_test || is_test_gated(&edge.cond);
            match resolve(ctx, edge, &exists) {
                Resolved::Child(c) => stack.push((c, child_test)),
                Resolved::Computed if !child_test => {
                    self.reach.tainted.insert(ctx.file.clone());
                }
                Resolved::Computed => {}
                Resolved::Missing(m) => self.reach.missing.push((ctx.file.clone(), m)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_scope::cfg::Cfg;

    fn edge(target: EdgeTarget, inline: Vec<InlineSeg>) -> Edge {
        Edge {
            target,
            cond: Cfg::Const(true),
            inline,
        }
    }

    fn m(name: &str, path: PathSpec) -> EdgeTarget {
        EdgeTarget::Mod {
            name: name.into(),
            path,
        }
    }

    fn file_of(r: Resolved) -> String {
        match r {
            Resolved::Child(c) => c.file,
            other => panic!("{other:?}"),
        }
    }

    // frob:tests crates/gob-symbols/src/test_scope/walk.rs::resolve
    #[test]
    fn mod_files_resolve_like_rustc() {
        let have = [
            "src/a.rs",
            "src/a/b.rs",
            "src/c/mod.rs",
            "src/a/foo.rs",
            "src/a/b/thread_files/tls.rs",
            "tests/h.rs",
        ];
        let exists = |f: &str| have.contains(&f);
        let lib = Ctx::owned("src/lib.rs");
        let a = resolve(&lib, &edge(m("a", PathSpec::Default), vec![]), &exists);
        let Resolved::Child(a) = a else { panic!() };
        assert_eq!((a.mod_dir.as_str(), a.path_base.as_str()), ("src/a", "src"));
        let b = resolve(&a, &edge(m("b", PathSpec::Default), vec![]), &exists);
        assert_eq!(file_of(b), "src/a/b.rs");
        let c = resolve(&lib, &edge(m("c", PathSpec::Default), vec![]), &exists);
        assert_eq!(file_of(c), "src/c/mod.rs");
        let h = edge(m("h", PathSpec::Literal("../tests/h.rs".into())), vec![]);
        assert_eq!(file_of(resolve(&lib, &h, &exists)), "tests/h.rs");
        let b_ctx = Ctx {
            file: "src/a/b.rs".into(),
            mod_dir: "src/a/b".into(),
            path_base: "src/a".into(),
        };
        let foo = edge(m("c", PathSpec::Literal("foo.rs".into())), vec![]);
        assert_eq!(file_of(resolve(&b_ctx, &foo, &exists)), "src/a/foo.rs");
        let tls = edge(
            m("state", PathSpec::Literal("tls.rs".into())),
            vec![InlineSeg::Path(PathSpec::Literal("thread_files".into()))],
        );
        assert_eq!(
            file_of(resolve(&b_ctx, &tls, &exists)),
            "src/a/b/thread_files/tls.rs"
        );
    }

    // frob:tests crates/gob-symbols/src/test_scope/walk.rs::resolve
    #[test]
    fn computed_absolute_and_escaping_paths_do_not_resolve() {
        let exists = |_: &str| true;
        let lib = Ctx::owned("src/lib.rs");
        let drive = "C:";
        let on_drive = format!("{drive}/x.rs");
        for p in ["/etc/x.rs", &on_drive, "../../../x.rs", "a\\b.rs"] {
            let e = edge(m("x", PathSpec::Literal(p.into())), vec![]);
            assert_eq!(resolve(&lib, &e, &exists), Resolved::Computed, "{p}");
        }
        let e = edge(EdgeTarget::Include(PathSpec::Computed), vec![]);
        assert_eq!(resolve(&lib, &e, &exists), Resolved::Computed);
        let e = edge(
            m("x", PathSpec::Default),
            vec![InlineSeg::Path(PathSpec::Computed)],
        );
        assert_eq!(resolve(&lib, &e, &exists), Resolved::Computed);
        let none = |_: &str| false;
        let e = edge(m("x", PathSpec::Default), vec![]);
        assert_eq!(
            resolve(&lib, &e, &none),
            Resolved::Missing("src/x.rs".into())
        );
    }

    // frob:tests crates/gob-symbols/src/test_scope/walk.rs::Walker.walk
    #[test]
    fn a_gated_edge_reaches_its_file_as_test_and_a_computed_include_taints() {
        let files: BTreeMap<String, String> = [
            (
                "src/lib.rs",
                "mod a;\n#[cfg(test)]\nmod t;\ninclude!(concat!(\"x\", \".rs\"));\n",
            ),
            ("src/a.rs", "include!(\"gen.rs\");\n"),
            ("src/gen.rs", "pub fn g() {}\n"),
            ("src/t.rs", "fn t() {}\n"),
        ]
        .into_iter()
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .collect();
        let mut w = Walker::new(&files, &[]);
        w.walk("src/lib.rs", true);
        let prod: Vec<&str> = w.reach.prod.iter().map(String::as_str).collect();
        assert_eq!(prod, ["src/a.rs", "src/gen.rs", "src/lib.rs"]);
        let test: Vec<&str> = w.reach.test.iter().map(String::as_str).collect();
        assert_eq!(test, ["src/t.rs"]);
        let tainted: Vec<&str> = w.reach.tainted.iter().map(String::as_str).collect();
        assert_eq!(tainted, ["src/lib.rs"]);
    }
}
