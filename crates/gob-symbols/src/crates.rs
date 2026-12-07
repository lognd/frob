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

/// Joins `base` and a relative `rel` (`..` and `.` folded) into a repo-relative `/` path.
pub(crate) fn join_rel(base: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    parts.join("/")
}

/// The value of `key = "..."` inside an inline table or line, if present.
fn quoted_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let at = text.find(&format!("{key} = \""))? + key.len() + 4;
    let rest = &text[at..];
    rest.find('"').map(|end| &rest[..end])
}

/// Dependency entries of a manifest: `(name, inline text)` per dependency line, and bare tables.
///
/// `dev` keeps the `[dev-dependencies]` tables; without it only what non-test code can link remains.
// frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
fn dependency_entries(manifest: &str, dev: bool) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_deps = false;
    let mut table_dep: Option<usize> = None;
    for raw in manifest.lines() {
        let line = raw.trim();
        if let Some(header) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            table_dep = None;
            let skipped = !dev && header.contains("dev-dependencies");
            in_deps =
                header.ends_with("dependencies") && !header.starts_with("workspace.") && !skipped;
            if skipped {
                continue;
            }
            if let Some((_, name)) = header.rsplit_once("dependencies.") {
                out.push((name.to_owned(), String::new()));
                table_dep = Some(out.len() - 1);
            }
            continue;
        }
        if let Some(i) = table_dep {
            out[i].1.push_str(line);
            out[i].1.push(' ');
        } else if in_deps && let Some((name, rest)) = line.split_once('=') {
            let name = name.trim();
            match name.strip_suffix(".workspace") {
                Some(bare) => out.push((bare.to_owned(), "workspace = true".to_owned())),
                None => out.push((name.to_owned(), rest.to_owned())),
            }
        }
    }
    out
}

/// The `[package] name` of a manifest, dashes mapped to underscores.
fn package_name_of(manifest: &str) -> Option<String> {
    let mut in_package = false;
    for raw in manifest.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
        } else if in_package
            && let Some((key, rest)) = line.split_once('=')
            && key.trim() == "name"
        {
            return quoted_value(&format!("name = {}", rest.trim()), "name")
                .map(|n| n.replace('-', "_"));
        }
    }
    None
}

impl CrateDeps {
    /// Dependency data for the work tree `root`.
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
            let mut in_ws = false;
            for raw in text.lines() {
                let line = raw.trim();
                if line.starts_with('[') {
                    in_ws = line == "[workspace.dependencies]";
                } else if in_ws
                    && let Some((name, rest)) = line.split_once('=')
                    && let Some(p) = quoted_value(rest, "path")
                {
                    s.workspace.insert(name.trim().to_owned(), join_rel("", p));
                }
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
            if self.root.join(&cur).join("Cargo.toml").is_file() && self.is_package_dir(&cur) {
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

    // frob:ticket 01M999YV2SDS4R7Y5N5B0S8P5S
    /// Whether the `Cargo.toml` of `dir` declares a package. A virtual workspace manifest (only
    /// `[workspace]`) owns no source files, so a stray file at the repository root is not a crate.
    /// An unreadable manifest counts as a package, as before.
    fn is_package_dir(&self, dir: &str) -> bool {
        let rel = if dir.is_empty() {
            "Cargo.toml".to_owned()
        } else {
            format!("{dir}/Cargo.toml")
        };
        match crate::manifest_read::read_manifest_under(&self.root, rel) {
            Ok(text) => text.lines().any(|l| l.trim() == "[package]"),
            Err(_) => true,
        }
    }

    fn direct_deps(&mut self, krate: &str) -> NamedDeps {
        self.deps_of(krate, true)
    }

    /// The direct dependencies of `krate`; `dev` adds its `[dev-dependencies]` (Cargo crates only).
    // frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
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
        for (name, inline) in dependency_entries(&text, dev) {
            let extern_name = name.replace('-', "_");
            if let Some(p) = quoted_value(&inline, "path") {
                deps.push((extern_name, join_rel(krate, p)));
            } else if inline.contains("workspace = true")
                && let Some(dir) = self.workspace.get(&name)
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
        from == to || self.transitive_deps(from).iter().any(|d| d == to)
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

    #[test]
    fn parses_path_workspace_and_table_dependencies() {
        let m = "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\nc.workspace = true\nserde = \"1\"\n[dev-dependencies.d]\npath = \"../d\"\n";
        let e = dependency_entries(m, true);
        let names: Vec<&str> = e.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["b", "c", "serde", "d"], "{e:?}");
        assert_eq!(quoted_value(&e[0].1, "path"), Some("../b"));
        assert!(e[1].1.contains("workspace = true"));
        assert_eq!(quoted_value(&e[3].1, "path"), Some("../d"));
    }

    // frob:ticket 01M98BEV7QARMMTN7GAFBV51ZG
    // frob:tests crates/gob-symbols/src/crates.rs::dependency_entries
    #[test]
    fn the_non_dev_view_drops_every_dev_dependency_table() {
        let m = "[dependencies]\nb = { path = \"../b\" }\n[dev-dependencies]\nx = { path = \"../x\" }\n[dev-dependencies.d]\npath = \"../d\"\n[build-dependencies]\nz = { path = \"../z\" }\n";
        let names: Vec<String> = dependency_entries(m, false)
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(names, ["b", "z"]);
    }

    #[test]
    fn package_name_maps_dashes() {
        let m = "[package]\nname = \"frob-ack\"\nversion = \"0\"\n[dependencies]\nname = \"no\"\n";
        assert_eq!(package_name_of(m).as_deref(), Some("frob_ack"));
        assert_eq!(package_name_of("[workspace]\n"), None);
    }

    #[test]
    fn join_rel_folds_dots() {
        assert_eq!(join_rel("crates/a", "../b"), "crates/b");
        assert_eq!(join_rel("", "crates/x"), "crates/x");
    }

    // frob:ticket 01M999YV2SDS4R7Y5N5B0S8P5S
    // frob:tests crates/gob-symbols/src/crates.rs::CrateDeps.crate_of
    #[test]
    fn a_virtual_workspace_manifest_owns_no_root_level_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        for (path, text) in [
            ("Cargo.toml", "[workspace]\n"),
            ("crates/a/Cargo.toml", "[package]\nname = \"a-lib\"\n"),
        ] {
            let full = dir.path().join(path);
            std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
            std::fs::write(full, text).expect("write");
        }
        let mut deps = CrateDeps::new(dir.path());
        assert_eq!(deps.crate_of(".github/scripts/tool.py"), None);
        assert_eq!(
            deps.crate_of("crates/a/src/lib.rs").as_deref(),
            Some("crates/a")
        );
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
}
