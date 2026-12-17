//! Cargo packages, their targets and their dependency edges by kind, read the way cargo reads them.
//!
//! Two sources give the same [`Package`] model: the manifests themselves (with target
//! autodiscovery over the input's file list) and `cargo metadata --no-deps` output, which is the
//! authority when present.

// frob:ticket 01MA0G55APP2PBADSJV1707WNY

use std::collections::{BTreeMap, BTreeSet};

use gob_path::{dir_of, normalize};

/// The kind of one cargo target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TargetKind {
    /// `lib`, `rlib` or `dylib`.
    Lib,
    /// `proc-macro`.
    ProcMacro,
    /// `bin`.
    Bin,
    /// `cdylib` or `staticlib`: shipped as built.
    Cdylib,
    /// The build script.
    Build,
    /// `[[test]]`.
    Test,
    /// `[[bench]]`.
    Bench,
    /// `[[example]]`.
    Example,
}

impl TargetKind {
    /// True for the kinds whose compilations are tests (`test`, `bench`, `example`).
    pub fn is_test_kind(self) -> bool {
        matches!(self, Self::Test | Self::Bench | Self::Example)
    }

    /// The kind cargo metadata spells `kind`; `None` for an unknown spelling.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    pub fn from_cargo(kind: &str) -> Option<Self> {
        Some(match kind {
            "lib" | "rlib" | "dylib" => Self::Lib,
            "proc-macro" => Self::ProcMacro,
            "bin" => Self::Bin,
            "cdylib" | "staticlib" => Self::Cdylib,
            "custom-build" => Self::Build,
            "test" => Self::Test,
            "bench" => Self::Bench,
            "example" => Self::Example,
            _ => return None,
        })
    }
}

/// One target: its kind and its root file, repo-relative.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Target {
    /// The target kind.
    pub kind: TargetKind,
    /// The crate root file.
    pub root: String,
}

/// The kind of one dependency edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepKind {
    /// `[dependencies]` (any platform, optional or not).
    Normal,
    /// `[build-dependencies]`.
    Build,
    /// `[dev-dependencies]`.
    Dev,
}

/// One dependency on a package of the input, by its directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// The depended-on package's directory, repo-relative.
    pub dir: String,
    /// The edge kind.
    pub kind: DepKind,
}

/// One cargo package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    /// The package directory, repo-relative (empty at the top).
    pub dir: String,
    /// False only for `publish = false` (or an empty registry list).
    pub publish: bool,
    /// Every target.
    pub targets: Vec<Target>,
    /// Edges to packages of the input; dependencies from a registry are left out.
    pub deps: Vec<Dependency>,
}

/// Name-to-directory maps a dependency without its own `path` is resolved through.
#[derive(Debug, Default)]
pub(crate) struct Resolvers {
    /// `[workspace.dependencies]` path entries by workspace directory, then dependency key.
    pub workspace: BTreeMap<String, BTreeMap<String, String>>,
    /// `[patch.*]` and `[replace]` path entries by package name.
    pub patch: BTreeMap<String, String>,
}

/// The `path` of a dependency spec, resolved under `base`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn spec_path(base: &str, spec: &toml::Value) -> Option<String> {
    let p = spec.as_table()?.get("path")?.as_str()?;
    normalize(base, p)
}

/// Adds the path entries of `[workspace.dependencies]` and `[patch.*]`/`[replace]` of the manifest at `dir`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
pub(crate) fn add_resolvers(dir: &str, table: &toml::Table, out: &mut Resolvers) {
    add_workspace_deps(dir, table, out);
    add_patches(dir, table, out);
}

/// Adds the path entries of `[workspace.dependencies]` of the manifest at `dir`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn add_workspace_deps(dir: &str, table: &toml::Table, out: &mut Resolvers) {
    let ws = table
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(toml::Value::as_table);
    for (name, spec) in ws.into_iter().flatten() {
        if let Some(p) = spec_path(dir, spec) {
            out.workspace
                .entry(dir.to_owned())
                .or_default()
                .insert(name.clone(), p);
        }
    }
}

/// Adds the path entries of `[patch.*]` and `[replace]` of the manifest at `dir`.
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
fn add_patches(dir: &str, table: &toml::Table, out: &mut Resolvers) {
    let patches = table
        .get("patch")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|t| t.values().filter_map(toml::Value::as_table));
    let replace = table.get("replace").and_then(toml::Value::as_table);
    for (name, spec) in patches.flatten().chain(replace.into_iter().flatten()) {
        let name = name.split(':').next().unwrap_or(name);
        if let Some(p) = spec_path(dir, spec) {
            out.patch.insert(name.to_owned(), p);
        }
    }
}

impl Resolvers {
    /// The directory of dependency `key` (spec `spec`) of the package at `dir`, when it is in the input.
    // frob:ticket 01MA0G55APP2PBADSJV1707WNY
    fn dir_of_dep(&self, dir: &str, key: &str, spec: &toml::Value) -> Option<String> {
        if let Some(p) = spec_path(dir, spec) {
            return Some(p);
        }
        let table = spec.as_table();
        let inherits = table
            .and_then(|t| t.get("workspace"))
            .and_then(toml::Value::as_bool)
            == Some(true);
        if inherits {
            let ws = self
                .workspace
                .iter()
                .filter(|(w, _)| is_under(dir, w))
                .max_by_key(|(w, _)| w.len())?;
            return ws.1.get(key).cloned();
        }
        let name = table
            .and_then(|t| t.get("package"))
            .and_then(toml::Value::as_str)
            .unwrap_or(key);
        self.patch.get(name).cloned()
    }
}

/// True when directory `dir` is `top` or under it.
fn is_under(dir: &str, top: &str) -> bool {
    top.is_empty() || dir == top || dir.starts_with(&format!("{top}/"))
}

/// The dependency edges of one manifest, including `[target.<cfg>.*]` tables.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn deps_of(dir: &str, table: &toml::Table, r: &Resolvers) -> Vec<Dependency> {
    let targets = table
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|t| t.values().filter_map(toml::Value::as_table));
    let mut out = Vec::new();
    for t in std::iter::once(table).chain(targets) {
        for (key, kind) in [
            ("dependencies", DepKind::Normal),
            ("build-dependencies", DepKind::Build),
            ("build_dependencies", DepKind::Build),
            ("dev-dependencies", DepKind::Dev),
            ("dev_dependencies", DepKind::Dev),
        ] {
            let entries = t.get(key).and_then(toml::Value::as_table);
            for (name, spec) in entries.into_iter().flatten() {
                if let Some(d) = r.dir_of_dep(dir, name, spec) {
                    out.push(Dependency { dir: d, kind });
                }
            }
        }
    }
    out
}

/// The `[package] publish` value: false only for `false` or an empty list.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn publishable(package: &toml::Table) -> bool {
    match package.get("publish") {
        Some(toml::Value::Boolean(b)) => *b,
        Some(toml::Value::Array(a)) => !a.is_empty(),
        _ => true,
    }
}

/// The package of manifest table `table` at directory `dir`; `None` when it has no `[package]`.
/// `files` is the input's file set, for target autodiscovery.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn package_of(
    dir: &str,
    table: &toml::Table,
    files: &BTreeSet<&str>,
    r: &Resolvers,
) -> Option<Package> {
    let package = table.get("package")?.as_table()?;
    let mut targets = discover(dir, table, package, files);
    targets.sort();
    targets.dedup();
    Some(Package {
        dir: dir.to_owned(),
        publish: publishable(package),
        targets,
        deps: deps_of(dir, table, r),
    })
}

/// A path under the package directory, when it stays inside the tree.
fn at(dir: &str, rel: &str) -> Option<String> {
    normalize(dir, rel)
}

/// Every target the manifest declares or cargo would discover.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn discover(
    dir: &str,
    table: &toml::Table,
    package: &toml::Table,
    files: &BTreeSet<&str>,
) -> Vec<Target> {
    let has = |rel: &str| at(dir, rel).filter(|p| files.contains(p.as_str()));
    let mut out = Vec::new();
    lib_target(dir, table, &has, &mut out);
    build_target(dir, package, &has, &mut out);
    let pkg_name = package
        .get("name")
        .and_then(toml::Value::as_str)
        .unwrap_or("");
    for (section, auto, kind, base) in [
        ("bin", "autobins", TargetKind::Bin, "src/bin"),
        ("test", "autotests", TargetKind::Test, "tests"),
        ("bench", "autobenches", TargetKind::Bench, "benches"),
        ("example", "autoexamples", TargetKind::Example, "examples"),
    ] {
        explicit_targets(
            dir,
            table.get(section),
            kind,
            base,
            pkg_name,
            &has,
            &mut out,
        );
        if package.get(auto).and_then(toml::Value::as_bool) != Some(false) {
            auto_targets(dir, kind, base, files, &mut out);
            if kind == TargetKind::Bin
                && let Some(p) = has("src/main.rs")
            {
                out.push(Target { kind, root: p });
            }
        }
    }
    out
}

/// The `[lib]` target: its `path` or `src/lib.rs`, its kind from `proc-macro` and `crate-type`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn lib_target(
    dir: &str,
    table: &toml::Table,
    has: &dyn Fn(&str) -> Option<String>,
    out: &mut Vec<Target>,
) {
    let lib = table.get("lib").and_then(toml::Value::as_table);
    let root = match lib
        .and_then(|l| l.get("path"))
        .and_then(toml::Value::as_str)
    {
        Some(p) => at(dir, p),
        None => has("src/lib.rs"),
    };
    let Some(root) = root else { return };
    let proc = lib
        .and_then(|l| l.get("proc-macro").or_else(|| l.get("proc_macro")))
        .and_then(toml::Value::as_bool)
        == Some(true);
    let types: Vec<&str> = lib
        .and_then(|l| l.get("crate-type").or_else(|| l.get("crate_type")))
        .and_then(toml::Value::as_array)
        .map(|a| a.iter().filter_map(toml::Value::as_str).collect())
        .unwrap_or_default();
    let mut kinds: Vec<TargetKind> = types
        .iter()
        .filter_map(|t| TargetKind::from_cargo(t))
        .collect();
    if proc {
        kinds.push(TargetKind::ProcMacro);
    }
    if kinds.is_empty() {
        kinds.push(TargetKind::Lib);
    }
    for kind in kinds {
        out.push(Target {
            kind,
            root: root.clone(),
        });
    }
}

/// The build script: `package.build` when a string, `build.rs` when present, none for `build = false`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn build_target(
    dir: &str,
    package: &toml::Table,
    has: &dyn Fn(&str) -> Option<String>,
    out: &mut Vec<Target>,
) {
    let root = match package.get("build") {
        Some(toml::Value::String(p)) => at(dir, p),
        Some(toml::Value::Boolean(false)) => None,
        _ => has("build.rs"),
    };
    if let Some(root) = root {
        out.push(Target {
            kind: TargetKind::Build,
            root,
        });
    }
}

/// The `[[bin]]`/`[[test]]`/`[[bench]]`/`[[example]]` entries of `section`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn explicit_targets(
    dir: &str,
    section: Option<&toml::Value>,
    kind: TargetKind,
    base: &str,
    pkg_name: &str,
    has: &dyn Fn(&str) -> Option<String>,
    out: &mut Vec<Target>,
) {
    let entries = section
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten();
    for t in entries.filter_map(toml::Value::as_table) {
        let name = t.get("name").and_then(toml::Value::as_str).unwrap_or("");
        let root = match t.get("path").and_then(toml::Value::as_str) {
            Some(p) => at(dir, p),
            None => has(&format!("{base}/{name}.rs"))
                .or_else(|| has(&format!("{base}/{name}/main.rs")))
                .or_else(|| {
                    (kind == TargetKind::Bin && name == pkg_name)
                        .then(|| has("src/main.rs"))
                        .flatten()
                }),
        };
        if let Some(root) = root {
            out.push(Target { kind, root });
        }
    }
}

/// True for a path with the `.rs` extension, spelled exactly so as cargo and rustc require.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub(crate) fn is_rust_file(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e == "rs")
}

/// Autodiscovered targets: `<base>/*.rs` and `<base>/*/main.rs`.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn auto_targets(
    dir: &str,
    kind: TargetKind,
    base: &str,
    files: &BTreeSet<&str>,
    out: &mut Vec<Target>,
) {
    let Some(base) = at(dir, base) else { return };
    let prefix = format!("{base}/");
    for f in files.iter().filter_map(|f| f.strip_prefix(prefix.as_str())) {
        let hit = match f.split('/').collect::<Vec<_>>().as_slice() {
            [one] => is_rust_file(one),
            [_, "main.rs"] => true,
            _ => false,
        };
        if hit {
            out.push(Target {
                kind,
                root: format!("{prefix}{f}"),
            });
        }
    }
}

/// `path` (absolute, from cargo) relative to the repository root `root`; `None` outside it.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn relative(path: &str, root: &str) -> Option<String> {
    let p = path.replace('\\', "/");
    let r = root.replace('\\', "/");
    let r = r.trim_end_matches('/');
    let rest = p.strip_prefix(r)?;
    if !(rest.is_empty() || rest.starts_with('/')) {
        return None;
    }
    normalize("", rest.trim_start_matches('/'))
}

/// The packages of `cargo metadata --format-version 1` output `json`, paths made relative to
/// `root`; `None` when it is not metadata. Dependencies outside `root` are left out.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
pub fn packages_from_metadata(json: &str, root: &str) -> Option<Vec<Package>> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    v.get("packages")?
        .as_array()?
        .iter()
        .map(|p| metadata_package(p, root))
        .collect()
}

/// One package of cargo metadata.
// frob:ticket 01MA0G55APP2PBADSJV1707WNY
fn metadata_package(p: &serde_json::Value, root: &str) -> Option<Package> {
    let manifest = relative(p.get("manifest_path")?.as_str()?, root)?;
    let publish = match p.get("publish") {
        Some(serde_json::Value::Array(a)) => !a.is_empty(),
        _ => true,
    };
    let mut targets = Vec::new();
    for t in p.get("targets")?.as_array()? {
        let src = relative(t.get("src_path")?.as_str()?, root)?;
        for k in t.get("kind")?.as_array()? {
            targets.push(Target {
                kind: TargetKind::from_cargo(k.as_str()?)?,
                root: src.clone(),
            });
        }
    }
    targets.sort();
    targets.dedup();
    let deps = p
        .get("dependencies")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|d| {
            let dir = relative(d.get("path")?.as_str()?, root)?;
            let kind = match d.get("kind").and_then(serde_json::Value::as_str) {
                Some("dev") => DepKind::Dev,
                Some("build") => DepKind::Build,
                _ => DepKind::Normal,
            };
            Some(Dependency { dir, kind })
        })
        .collect();
    Some(Package {
        dir: dir_of(&manifest).to_owned(),
        publish,
        targets,
        deps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use TargetKind::{Bench, Bin, Build, Example, Lib, ProcMacro, Test};

    fn pkg(dir: &str, manifest: &str, files: &[&str]) -> Package {
        let table: toml::Table = manifest.parse().expect("toml");
        let set: BTreeSet<&str> = files.iter().copied().collect();
        package_of(dir, &table, &set, &Resolvers::default()).expect("package")
    }

    fn roots(p: &Package) -> Vec<(TargetKind, &str)> {
        p.targets
            .iter()
            .map(|t| (t.kind, t.root.as_str()))
            .collect()
    }

    // frob:tests crates/gob-symbols/src/test_scope/targets.rs::package_of
    #[test]
    fn autodiscovery_finds_every_target_kind() {
        let p = pkg(
            "c",
            "[package]\nname = \"c\"\n",
            &[
                "c/src/lib.rs",
                "c/src/main.rs",
                "c/src/bin/tool.rs",
                "c/src/bin/multi/main.rs",
                "c/src/bin/multi/helper.rs",
                "c/tests/it.rs",
                "c/tests/common/mod.rs",
                "c/benches/b.rs",
                "c/examples/e.rs",
                "c/build.rs",
            ],
        );
        assert_eq!(
            roots(&p),
            [
                (Lib, "c/src/lib.rs"),
                (Bin, "c/src/bin/multi/main.rs"),
                (Bin, "c/src/bin/tool.rs"),
                (Bin, "c/src/main.rs"),
                (Build, "c/build.rs"),
                (Test, "c/tests/it.rs"),
                (Bench, "c/benches/b.rs"),
                (Example, "c/examples/e.rs"),
            ]
        );
        assert!(p.publish);
    }

    // frob:tests crates/gob-symbols/src/test_scope/targets.rs::package_of
    #[test]
    fn explicit_targets_and_switches_are_read() {
        let p = pkg(
            "",
            "[package]\nname = \"p\"\npublish = false\nautotests = false\nbuild = false\n[lib]\npath = \"src/l.rs\"\nproc-macro = true\n[[test]]\nname = \"it\"\npath = \"src/it.rs\"\n[[example]]\nname = \"ex\"\n",
            &[
                "src/l.rs",
                "src/it.rs",
                "tests/auto.rs",
                "examples/ex.rs",
                "build.rs",
            ],
        );
        assert_eq!(
            roots(&p),
            [
                (ProcMacro, "src/l.rs"),
                (Test, "src/it.rs"),
                (Example, "examples/ex.rs")
            ]
        );
        assert!(!p.publish);
    }

    // frob:tests crates/gob-symbols/src/test_scope/targets.rs::package_of
    #[test]
    fn dependencies_resolve_by_path_workspace_and_patch_with_their_kind() {
        let mut r = Resolvers::default();
        let root: toml::Table = "[workspace.dependencies]\nw = { path = \"crates/w\" }\n[patch.crates-io]\nreg = { path = \"vendor/reg\" }\n"
            .parse()
            .expect("toml");
        add_resolvers("", &root, &mut r);
        let table: toml::Table = "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\nw.workspace = true\nreg = \"1\"\nserde = \"1\"\n[dev-dependencies]\nd = { path = \"../d\" }\n[target.'cfg(windows)'.build-dependencies]\nz = { path = \"../z\" }\n"
            .parse()
            .expect("toml");
        let p = package_of("crates/a", &table, &BTreeSet::new(), &r).expect("pkg");
        let mut got: Vec<(&str, DepKind)> =
            p.deps.iter().map(|d| (d.dir.as_str(), d.kind)).collect();
        got.sort_by_key(|g| g.0);
        assert_eq!(
            got,
            [
                ("crates/b", DepKind::Normal),
                ("crates/d", DepKind::Dev),
                ("crates/w", DepKind::Normal),
                ("crates/z", DepKind::Build),
                ("vendor/reg", DepKind::Normal),
            ]
        );
    }

    // frob:tests crates/gob-symbols/src/test_scope/targets.rs::packages_from_metadata
    #[test]
    fn cargo_metadata_gives_the_same_model() {
        let drive = "C:";
        let root = format!("{drive}\\r");
        let json =
            r#"{"packages":[{"name":"a","manifest_path":"@R@\\crates\\a\\Cargo.toml","publish":[],
            "targets":[{"kind":["lib"],"src_path":"@R@\\crates\\a\\src\\lib.rs"},
                       {"kind":["example"],"src_path":"@R@\\crates\\a\\examples\\e.rs"}],
            "dependencies":[{"name":"b","kind":"dev","path":"@R@\\crates\\b"},
                            {"name":"serde","kind":null}]}]}"#
                .replace("@R@", &root.replace('\\', "\\\\"));
        let ps = packages_from_metadata(&json, &root).expect("metadata");
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].dir, "crates/a");
        assert!(!ps[0].publish);
        assert_eq!(
            roots(&ps[0]),
            [
                (TargetKind::Lib, "crates/a/src/lib.rs"),
                (TargetKind::Example, "crates/a/examples/e.rs")
            ]
        );
        assert_eq!(
            ps[0].deps,
            [Dependency {
                dir: "crates/b".into(),
                kind: DepKind::Dev
            }]
        );
        assert!(packages_from_metadata("{}", "/r").is_none());
        assert_eq!(relative("/rx/a.rs", "/r"), None);
    }
}
