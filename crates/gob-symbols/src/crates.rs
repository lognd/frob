//! Workspace crate dependency closure, so a call can only reach crates it links.
//!
//! Shared by the symbol graph (cross-crate path resolution through `use`
//! imports) and COV001's unresolved-call poison. Rust can
//! only call into the crate itself and the crates it (transitively) depends
//! on, so callables elsewhere are ruled out soundly. Only path and workspace
//! dependencies matter (external crates hold no repository callables). A file
//! with no `Cargo.toml` above it is never ruled out.

// frob:ticket 01M3ZR5KCPY3E3NFCVFS404RDJ
// frob:ticket 01M3ZVQA77ZEK9DXEN5Z0XMZEG
// frob:ticket 01M44YQW33GJMXQ8PQBECEBCQ1
// frob:ticket 01M47QKTN549397AFFSC3DEAQX
// frob:ticket 01M44YQWGP5553K61QKC8HB0GQ

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::dotnet::{Assignment, DotnetProjects, MalformedProject};
use crate::nodejs::{JsResolution, NodeProjects};
use crate::unity_project::{UnityAssignment, UnityProjects, is_unity_package};
use gob_path::normalize_clamped;

/// Named direct dependencies: (extern crate name with dashes mapped to underscores, crate directory).
type NamedDeps = Vec<(String, String)>;

/// Lazily parsed crate manifests and their transitive dependency closures.
#[derive(Debug)]
pub struct CrateDeps {
    root: PathBuf,
    /// Repo-relative dir of each `[workspace.dependencies]` path entry, by dependency name.
    workspace: HashMap<String, String>,
    /// Nearest manifest directory per source directory (`None`: no manifest above).
    owner: HashMap<String, Option<String>>,
    direct: HashMap<String, NamedDeps>,
    /// Like `direct` without `[dev-dependencies]`: what a crate's non-test code can call.
    normal: HashMap<String, NamedDeps>,
    names: HashMap<String, Option<String>>,
    closure: HashMap<String, BTreeSet<String>>,
    normal_closure: HashMap<String, BTreeSet<String>>,
    dotnet: DotnetProjects,
    unity: UnityProjects,
    node: NodeProjects,
}

/// One dependency entry of a Cargo manifest, read from its TOML table.
#[derive(Debug, PartialEq, Eq)]
struct Dep {
    /// The dependency key as written (dashes kept).
    name: String,
    /// The `path = ".."` value, when the entry has one.
    path: Option<String>,
    /// True for `workspace = true` (also `name.workspace = true`).
    workspace: bool,
}

/// The TOML table of `manifest`; `None` when it is not valid TOML.
// frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
fn manifest_table(manifest: &str) -> Option<toml::Table> {
    manifest.parse().ok()
}

/// The entry for dependency `name` with spec `spec` (a version string or a table).
// frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
fn dep_of(name: &str, spec: &toml::Value) -> Dep {
    let table = spec.as_table();
    Dep {
        name: name.to_owned(),
        path: table
            .and_then(|t| t.get("path"))
            .and_then(toml::Value::as_str)
            .map(str::to_owned),
        workspace: table
            .and_then(|t| t.get("workspace"))
            .and_then(toml::Value::as_bool)
            == Some(true),
    }
}

/// Appends the `[dependencies]`, `[build-dependencies]` and (with `dev`) `[dev-dependencies]` of `table`.
// frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
fn collect_dep_tables(table: &toml::Table, dev: bool, out: &mut Vec<Dep>) {
    for key in ["dependencies", "build-dependencies", "dev-dependencies"] {
        if key == "dev-dependencies" && !dev {
            continue;
        }
        let Some(deps) = table.get(key).and_then(toml::Value::as_table) else {
            continue;
        };
        out.extend(deps.iter().map(|(name, spec)| dep_of(name, spec)));
    }
}

/// Dependency entries of a manifest, including those under `[target.<cfg>.*]`.
///
/// `dev` keeps the `[dev-dependencies]` tables; without it only what non-test code can link remains.
// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
// frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
fn dependency_entries(manifest: &str, dev: bool) -> Vec<Dep> {
    let mut out = Vec::new();
    let Some(table) = manifest_table(manifest) else {
        return out;
    };
    collect_dep_tables(&table, dev, &mut out);
    let targets = table.get("target").and_then(toml::Value::as_table);
    for target in targets.into_iter().flat_map(toml::Table::values) {
        if let Some(t) = target.as_table() {
            collect_dep_tables(t, dev, &mut out);
        }
    }
    out
}

/// The `[workspace.dependencies]` entries of a manifest that have a `path`: `(name, path)`.
// frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
fn workspace_paths(manifest: &str) -> Vec<(String, String)> {
    let Some(table) = manifest_table(manifest) else {
        return Vec::new();
    };
    let deps = table
        .get("workspace")
        .and_then(toml::Value::as_table)
        .and_then(|w| w.get("dependencies"))
        .and_then(toml::Value::as_table);
    deps.into_iter()
        .flatten()
        .filter_map(|(name, spec)| Some((name.clone(), dep_of(name, spec).path?)))
        .collect()
}

/// The extern names (dashes mapped to underscores) of the dependencies of `manifest` that live
/// outside the repository: every `[dependencies]`, `[build-dependencies]`, `[dev-dependencies]`
/// and target-specific entry with no `path`, and no `workspace = true` that the workspace
/// manifest `workspace` maps to a path (unknown-callee.md C12).
// frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
#[must_use]
pub fn registry_dependencies(manifest: &str, workspace: &str) -> BTreeSet<String> {
    let in_repo: BTreeSet<String> = workspace_paths(workspace)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    dependency_entries(manifest, true)
        .into_iter()
        .filter(|d| d.path.is_none() && !(d.workspace && in_repo.contains(&d.name)))
        .map(|d| d.name.replace('-', "_"))
        .collect()
}

/// The `[package] name` of a manifest, dashes mapped to underscores.
// frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
fn package_name_of(manifest: &str) -> Option<String> {
    let table = manifest_table(manifest)?;
    let name = table.get("package")?.as_table()?.get("name")?.as_str()?;
    Some(name.replace('-', "_"))
}

impl CrateDeps {
    /// Dependency data for the work tree `root`.
    // frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
    pub fn new(root: &Path) -> Self {
        let mut s = Self {
            root: root.to_path_buf(),
            workspace: HashMap::new(),
            owner: HashMap::new(),
            direct: HashMap::new(),
            normal: HashMap::new(),
            names: HashMap::new(),
            closure: HashMap::new(),
            normal_closure: HashMap::new(),
            dotnet: DotnetProjects::new(root),
            unity: UnityProjects::new(root),
            node: NodeProjects::new(root),
        };
        if let Ok(text) = crate::manifest_read::read_manifest_under(root, "Cargo.toml") {
            for (name, p) in workspace_paths(&text) {
                s.workspace.insert(name, normalize_clamped("", &p));
            }
        }
        s
    }

    /// The directory of the crate owning repo-relative file `path`, when a manifest sits above it.
    pub fn crate_of(&mut self, path: &str) -> Option<String> {
        if is_js(path) {
            return self.node.owner(path);
        }
        if is_cs(path) {
            match self.unity.assign(path) {
                UnityAssignment::Assembly(id) => return Some(id),
                UnityAssignment::Ignored => return None,
                UnityAssignment::None => {}
            }
            return match self.dotnet.assign(path) {
                Assignment::Project(p) => Some(p),
                Assignment::Ignored | Assignment::None => None,
            };
        }
        let dir = path.rsplit_once('/').map_or("", |(d, _)| d).to_owned();
        if let Some(hit) = self.owner.get(&dir) {
            return hit.clone();
        }
        let mut cur = dir.clone();
        let found = loop {
            if self.root.join(&cur).join("Cargo.toml").is_file() {
                break Some(cur.clone());
            }
            match cur.rsplit_once('/') {
                Some((up, _)) => cur = up.to_owned(),
                None if cur.is_empty() => break None,
                None => cur = String::new(),
            }
        };
        self.owner.insert(dir, found.clone());
        found
    }

    fn direct_deps(&mut self, krate: &str) -> NamedDeps {
        self.deps_of(krate, true)
    }

    /// The direct dependencies of `krate`; `dev` adds its `[dev-dependencies]` (Cargo crates only).
    // frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
    // frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
    fn deps_of(&mut self, krate: &str, dev: bool) -> NamedDeps {
        let cache = if dev { &self.direct } else { &self.normal };
        if let Some(d) = cache.get(krate) {
            return d.clone();
        }
        if is_package_json(krate) {
            let deps = self.node.workspace_deps(krate);
            self.direct.insert(krate.to_owned(), deps.clone());
            return deps;
        }
        if is_unity_package(krate) {
            let deps: NamedDeps = self
                .unity
                .references(krate)
                .into_iter()
                .map(|r| (self.unity.assembly_name(&r), r))
                .collect();
            self.direct.insert(krate.to_owned(), deps.clone());
            return deps;
        }
        if is_csproj(krate) {
            let deps: NamedDeps = self
                .dotnet
                .references(krate)
                .into_iter()
                .map(|r| (self.dotnet.assembly_name(&r), r))
                .collect();
            self.direct.insert(krate.to_owned(), deps.clone());
            return deps;
        }
        let text = crate::manifest_read::read_manifest_under(
            &self.root,
            Path::new(krate).join("Cargo.toml"),
        )
        .unwrap_or_default();
        let mut deps = Vec::new();
        for dep in dependency_entries(&text, dev) {
            let extern_name = dep.name.replace('-', "_");
            if let Some(p) = &dep.path {
                deps.push((extern_name, normalize_clamped(krate, p)));
            } else if dep.workspace
                && let Some(dir) = self.workspace.get(&dep.name)
            {
                deps.push((extern_name, dir.clone()));
            }
        }
        let cache = if dev {
            &mut self.direct
        } else {
            &mut self.normal
        };
        cache.insert(krate.to_owned(), deps.clone());
        deps
    }

    /// The crate directories `krate` depends on directly, without `[dev-dependencies]`, sorted and distinct.
    // frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
    pub fn normal_deps(&mut self, krate: &str) -> Vec<String> {
        let dirs: BTreeSet<String> = self
            .deps_of(krate, false)
            .into_iter()
            .map(|(_, dir)| dir)
            .collect();
        dirs.into_iter().collect()
    }

    /// The package name of crate directory `krate`, dashes mapped to underscores (its extern name).
    pub fn package_name(&mut self, krate: &str) -> Option<String> {
        if let Some(n) = self.names.get(krate) {
            return n.clone();
        }
        if is_package_json(krate) {
            let name = Some(self.node.package_name(krate));
            self.names.insert(krate.to_owned(), name.clone());
            return name;
        }
        if is_unity_package(krate) {
            let name = Some(self.unity.assembly_name(krate));
            self.names.insert(krate.to_owned(), name.clone());
            return name;
        }
        if is_csproj(krate) {
            let name = Some(self.dotnet.assembly_name(krate));
            self.names.insert(krate.to_owned(), name.clone());
            return name;
        }
        let text = crate::manifest_read::read_manifest_under(
            &self.root,
            Path::new(krate).join("Cargo.toml"),
        )
        .unwrap_or_default();
        let name = package_name_of(&text);
        self.names.insert(krate.to_owned(), name.clone());
        name
    }

    /// Every extern crate name nameable inside crate `from` (itself and its direct dependencies) with its directory.
    pub fn extern_crates(&mut self, from: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = self.direct_deps(from);
        if let Some(own) = self.package_name(from) {
            out.push((own, from.to_owned()));
        }
        out
    }

    // frob:ticket 01MAHQJ0F6036KBJGMN4XKPXZ1
    /// True when `to` is in the transitive closure of `from`, without cloning the closure per query.
    fn links(&mut self, from: &str, to: &str) -> bool {
        if !self.closure.contains_key(from) {
            self.transitive_deps(from);
        }
        self.closure[from].contains(to)
    }

    /// Every crate directory that code in crate `from` links transitively (not `from` itself).
    pub fn transitive_deps(&mut self, from: &str) -> Vec<String> {
        if !self.closure.contains_key(from) {
            let mut seen = BTreeSet::new();
            let mut stack = vec![from.to_owned()];
            while let Some(c) = stack.pop() {
                for (_, d) in self.direct_deps(&c) {
                    if seen.insert(d.clone()) {
                        stack.push(d);
                    }
                }
            }
            tracing::debug!(krate = from, deps = seen.len(), "crate dependency closure");
            self.closure.insert(from.to_owned(), seen);
        }
        self.closure[from].iter().cloned().collect()
    }

    /// Like [`Self::transitive_deps`] without any `[dev-dependencies]`: the crates `from`'s non-test code links.
    // frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
    pub fn transitive_normal_deps(&mut self, from: &str) -> Vec<String> {
        if !self.normal_closure.contains_key(from) {
            let mut seen = BTreeSet::new();
            let mut stack = vec![from.to_owned()];
            while let Some(c) = stack.pop() {
                for (_, d) in self.deps_of(&c, false) {
                    if seen.insert(d.clone()) {
                        stack.push(d);
                    }
                }
            }
            self.normal_closure.insert(from.to_owned(), seen);
        }
        self.normal_closure[from].iter().cloned().collect()
    }

    /// The crates a test, bench or example of `from` links: its direct dependencies with its own
    /// `[dev-dependencies]`, and the normal dependencies of each of those. A dependency's own
    /// dev-dependencies are not linked into its dependents.
    // frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
    pub fn linked_deps(&mut self, from: &str) -> Vec<String> {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for (_, d) in self.direct_deps(from) {
            seen.insert(d.clone());
            seen.extend(self.transitive_normal_deps(&d));
        }
        seen.remove(from);
        seen.into_iter().collect()
    }

    /// True when code in crate `from` can call code in crate `to` (itself or a transitive dependency).
    pub fn can_reach(&mut self, from: &str, to: &str) -> bool {
        if (is_csproj(from) && self.dotnet.is_unresolved(from))
            || (is_csproj(to) && self.dotnet.is_unresolved(to))
            || (is_unity_package(from) && self.unity.is_unresolved(from))
            || (is_unity_package(to) && self.unity.is_unresolved(to))
            || (is_package_json(from) && self.node.is_unresolved(from))
            || (is_package_json(to) && self.node.is_unresolved(to))
        {
            return true;
        }
        from == to || self.links(from, to)
    }

    /// Like [`Self::can_reach`] for files, never ruling out a file with no manifest above it.
    pub fn file_can_reach(&mut self, from_file: &str, to_file: &str) -> bool {
        match (self.crate_of(from_file), self.crate_of(to_file)) {
            // A TypeScript file can also reach another package through a tsconfig alias, so only
            // Cargo and .NET packages are ever ruled out.
            (Some(a), Some(b))
                if !is_package_json(&a)
                    && !is_package_json(&b)
                    && (is_csproj(&a) || is_unity_package(&a))
                        == (is_csproj(&b) || is_unity_package(&b)) =>
            {
                self.can_reach(&a, &b)
            }
            _ => true,
        }
    }
}

/// True for a C# source path.
fn is_cs(path: &str) -> bool {
    crate::dotnet::has_ext(path, "cs")
}

/// True for a TypeScript or JavaScript source path.
fn is_js(path: &str) -> bool {
    crate::typescript::is_typescript_path(path)
}

/// True when a package id is a `package.json` path (a Node package).
fn is_package_json(id: &str) -> bool {
    id == "package.json" || id.ends_with("/package.json")
}

/// True when a package id is a `.csproj` path (a .NET project package).
fn is_csproj(id: &str) -> bool {
    id.ends_with(".csproj")
}

impl CrateDeps {
    /// Malformed `.csproj`, `.sln`, `package.json` and tsconfig files among repo-relative `files` (each an Unresolved project).
    pub fn malformed_projects(&mut self, files: &[&str]) -> Vec<MalformedProject> {
        let mut out = self.dotnet.malformed(files);
        if files
            .iter()
            .any(|f| f.ends_with(".asmdef") || f.ends_with(".asmref"))
        {
            out.extend(self.unity.findings(files));
        }
        out.extend(
            self.node
                .malformed(files)
                .into_iter()
                .map(|(path, reason)| MalformedProject { path, reason }),
        );
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
    }

    /// What the non-relative specifier `spec` imported by TypeScript file `from` can name.
    pub fn js_resolve(&mut self, from: &str, spec: &str) -> JsResolution {
        self.node.resolve(from, spec)
    }

    /// The Unity assembly model (`.asmdef` and `.asmref`) of this work tree.
    pub fn unity(&mut self) -> &mut UnityProjects {
        &mut self.unity
    }

    /// The `.csproj` packages a `.sln` lists, repo-relative.
    pub fn solution_packages(&self, sln: &str) -> Vec<String> {
        self.dotnet.solution_projects(sln).unwrap_or_default()
    }

    /// Namespaces the SDK imports project-wide for the project owning C# file `path` (empty when none).
    pub fn implicit_usings_of(&mut self, path: &str) -> Vec<String> {
        match self.dotnet.assign(path) {
            Assignment::Project(p) => match self.dotnet.load(&p) {
                Ok(proj) => proj.implicit_usings(),
                Err(_) => Vec::new(),
            },
            Assignment::Ignored | Assignment::None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
    // frob:tests crates/gob-symbols/src/crates.rs::dependency_entries
    #[test]
    fn parses_path_workspace_and_table_dependencies() {
        let m = "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\nc.workspace = true\nserde = \"1\"\n[dev-dependencies.d]\npath = \"../d\"\n";
        let e = dependency_entries(m, true);
        let names: Vec<&str> = e.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["b", "c", "serde", "d"], "{e:?}");
        assert_eq!(e[0].path.as_deref(), Some("../b"));
        assert!(e[1].workspace);
        assert_eq!(e[2].path, None);
        assert_eq!(e[3].path.as_deref(), Some("../d"));
    }

    // frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
    // frob:tests crates/gob-symbols/src/crates.rs::dependency_entries
    #[test]
    fn a_path_split_over_lines_or_in_a_comment_is_read_by_the_toml_parser() {
        let m = "[dependencies]\n# x = { path = \"../no\" }\nb = {\n  path = \"../b\", # note\n  version = \"1\"\n}\n\n[target.'cfg(unix)'.dependencies]\nu = { path = \"../u\" }\n";
        let e = dependency_entries(m, false);
        let got: Vec<(&str, Option<&str>)> = e
            .iter()
            .map(|d| (d.name.as_str(), d.path.as_deref()))
            .collect();
        assert_eq!(got, [("b", Some("../b")), ("u", Some("../u"))]);
    }

    // frob:ticket 01M9GMJZME11MHYAJ71YY9DAWA
    // frob:tests crates/gob-symbols/src/crates.rs::workspace_paths
    #[test]
    fn workspace_paths_lists_only_path_entries() {
        let m = "[workspace.dependencies]\na = { path = \"crates/a\" }\nserde = \"1\"\nb = { version = \"1\", path = \"crates/b\" }\n";
        assert_eq!(
            workspace_paths(m),
            [
                ("a".to_owned(), "crates/a".to_owned()),
                ("b".to_owned(), "crates/b".to_owned())
            ]
        );
        assert!(workspace_paths("not [ toml").is_empty());
    }

    // frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
    // frob:tests crates/gob-symbols/src/crates.rs::dependency_entries
    #[test]
    fn the_non_dev_view_drops_every_dev_dependency_table() {
        let m = "[dependencies]\nb = { path = \"../b\" }\n[dev-dependencies]\nx = { path = \"../x\" }\n[dev-dependencies.d]\npath = \"../d\"\n[build-dependencies]\nz = { path = \"../z\" }\n";
        let names: Vec<String> = dependency_entries(m, false)
            .into_iter()
            .map(|d| d.name)
            .collect();
        assert_eq!(names, ["b", "z"]);
    }

    // frob:ticket 01MA0FFNWXTWX4HR2Q4D11N3R9
    // frob:tests crates/gob-symbols/src/crates.rs::registry_dependencies
    #[test]
    fn registry_dependencies_drop_path_and_workspace_path_entries() {
        let ws = "[workspace.dependencies]\nlocal-a = { path = \"crates/a\" }\nserde = \"1\"\n";
        let m = "[dependencies]\nlocal-a.workspace = true\nserde.workspace = true\nb = { path = \"../b\" }\nserde-json = \"1\"\n[dev-dependencies]\ntempfile = \"3\"\n";
        let got: Vec<String> = registry_dependencies(m, ws).into_iter().collect();
        assert_eq!(got, ["serde", "serde_json", "tempfile"]);
    }

    #[test]
    fn package_name_maps_dashes() {
        let m = "[package]\nname = \"frob-ack\"\nversion = \"0\"\n[dependencies]\nname = \"no\"\n";
        assert_eq!(package_name_of(m).as_deref(), Some("frob_ack"));
        assert_eq!(package_name_of("[workspace]\n"), None);
    }

    // frob:tests crates/gob-symbols/src/crates.rs::CrateDeps.extern_crates
    #[test]
    fn extern_crates_name_the_crate_itself_and_its_direct_dependencies() {
        let dir = tempfile::tempdir().expect("tempdir");
        for (path, text) in [
            ("Cargo.toml", "[workspace]\n"),
            ("crates/a/Cargo.toml", "[package]\nname = \"a-lib\"\n"),
            (
                "crates/b/Cargo.toml",
                "[package]\nname = \"b-app\"\n[dependencies]\na-lib = { path = \"../a\" }\n",
            ),
        ] {
            let full = dir.path().join(path);
            std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
            std::fs::write(full, text).expect("write");
        }
        let mut deps = CrateDeps::new(dir.path());
        let mut names = deps.extern_crates("crates/b");
        names.sort();
        assert_eq!(
            names,
            [
                ("a_lib".to_owned(), "crates/a".to_owned()),
                ("b_app".to_owned(), "crates/b".to_owned())
            ]
        );
        assert_eq!(
            deps.crate_of("crates/b/tests/t.rs").as_deref(),
            Some("crates/b")
        );
        assert!(deps.can_reach("crates/b", "crates/a"));
        assert!(!deps.can_reach("crates/a", "crates/b"));
    }

    // frob:ticket 01MAFBSYVE3CB8Y3VM60Q6QT2T
    // frob:tests crates/gob-symbols/src/crates.rs::CrateDeps.linked_deps
    #[test]
    fn linked_deps_include_own_dev_dependencies_but_not_a_dependency_of_a_dependency() {
        let dir = tempfile::tempdir().expect("tempdir");
        for (path, text) in [
            ("Cargo.toml", "[workspace]\n"),
            (
                "crates/a/Cargo.toml",
                "[package]\nname = \"a\"\n[dependencies]\nc = { path = \"../c\" }\n[dev-dependencies]\nb = { path = \"../b\" }\n",
            ),
            ("crates/b/Cargo.toml", "[package]\nname = \"b\"\n"),
            ("crates/c/Cargo.toml", "[package]\nname = \"c\"\n"),
            (
                "crates/d/Cargo.toml",
                "[package]\nname = \"d\"\n[dependencies]\na = { path = \"../a\" }\n",
            ),
        ] {
            let full = dir.path().join(path);
            std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
            std::fs::write(full, text).expect("write");
        }
        let mut deps = CrateDeps::new(dir.path());
        assert_eq!(deps.linked_deps("crates/a"), ["crates/b", "crates/c"]);
        assert_eq!(deps.linked_deps("crates/d"), ["crates/a", "crates/c"]);
    }
}
