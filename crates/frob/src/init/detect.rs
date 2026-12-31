//! What `frob init` finds already in the repository: its CI configuration and its monorepo layout.
//!
//! Everything here is read from the files' structure (the workflow YAML, `Cargo.toml`, `package.json`,
//! `pnpm-workspace.yaml`), never matched as text. Detection only reads; init writes nothing it detects.

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD

use std::path::Path;

use schemars::JsonSchema;
use serde::Serialize;

/// Directory of the GitHub Actions workflows.
const WORKFLOWS_DIR: &str = ".github/workflows";

/// CI systems recognised by a single well-known file: `(repo-relative path, provider)`.
const OTHER_CI: [(&str, &str); 5] = [
    (".gitlab-ci.yml", "gitlab-ci"),
    (".circleci/config.yml", "circleci"),
    ("azure-pipelines.yml", "azure-pipelines"),
    ("Jenkinsfile", "jenkins"),
    (".travis.yml", "travis"),
];

/// One CI configuration file found in the repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct CiConfig {
    /// Repo-relative path, forward slashes.
    pub path: String,
    /// The CI system (`github-actions`, `gitlab-ci`, ...).
    pub provider: String,
    /// The workflow's `name:` (GitHub Actions only).
    pub name: Option<String>,
    /// The events that trigger it (GitHub Actions only).
    pub triggers: Vec<String>,
    /// The job ids (GitHub Actions only).
    pub jobs: Vec<String>,
    /// True when a step already runs `frob` (GitHub Actions only).
    pub runs_frob: bool,
    /// Why the file could not be read as a workflow, when it could not.
    pub problem: Option<String>,
}

/// A workspace declared by a manifest, with its members.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct WorkspaceInfo {
    /// `cargo`, `npm` or `pnpm`.
    pub kind: String,
    /// Repo-relative path of the manifest declaring it.
    pub manifest: String,
    /// Repo-relative member directories (patterns the detector cannot expand are kept as written).
    pub members: Vec<String>,
}

/// Everything init detected.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Detected {
    /// CI configuration files, by path.
    pub ci: Vec<CiConfig>,
    /// Workspaces declared at the repository root.
    pub workspaces: Vec<WorkspaceInfo>,
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// Detect the CI configuration and workspaces under `root`.
pub fn detect(root: &Path) -> Detected {
    let mut ci = github_workflows(root);
    ci.extend(other_ci(root));
    let workspaces = [
        cargo_workspace(root),
        npm_workspace(root),
        pnpm_workspace(root),
    ]
    .into_iter()
    .flatten()
    .collect();
    Detected { ci, workspaces }
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The sorted file names of the YAML files under `.github/workflows`, none when it cannot be read.
fn workflow_names(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(WORKFLOWS_DIR)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| is_yaml(&e.path()))
        .filter_map(|e| gob_path::exact_text(&e.file_name()).map(str::to_owned))
        .collect();
    names.sort();
    names
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The workflow files under `.github/workflows`, summarised from their YAML, by path.
fn github_workflows(root: &Path) -> Vec<CiConfig> {
    workflow_names(root)
        .iter()
        .map(|n| workflow_config(root, &format!("{WORKFLOWS_DIR}/{n}")))
        .collect()
}

/// Whether `path` has a `.yml` or `.yaml` extension, in any case.
fn is_yaml(path: &Path) -> bool {
    path.extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("yml") || x.eq_ignore_ascii_case("yaml"))
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// The summary of the workflow at repo-relative `rel`, or a `problem` when it cannot be read or parsed.
fn workflow_config(root: &Path, rel: &str) -> CiConfig {
    let mut config = CiConfig {
        path: rel.to_owned(),
        provider: "github-actions".to_owned(),
        name: None,
        triggers: Vec::new(),
        jobs: Vec::new(),
        runs_frob: false,
        problem: None,
    };
    let text = match gob_fs::read_regular_capped(&root.join(rel), gob_fs::MAX_CONFIG_BYTES) {
        Ok(Some(t)) => t,
        Ok(None) => {
            config.problem = Some("unreadable: not found".to_owned());
            return config;
        }
        Err(e) => {
            config.problem = Some(format!("unreadable: {e}"));
            return config;
        }
    };
    match super::workflow_yaml::summarize_workflow(&text) {
        Ok(s) => {
            config.name = s.name;
            config.triggers = s.triggers;
            config.jobs = s.jobs;
            config.runs_frob = s.runs_frob;
        }
        Err(why) => config.problem = Some(format!("not a workflow: {why}")),
    }
    config
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// The other CI systems recognised by their one conventional file.
fn other_ci(root: &Path) -> Vec<CiConfig> {
    OTHER_CI
        .iter()
        .filter(|(path, _)| root.join(path).is_file())
        .map(|(path, provider)| CiConfig {
            path: (*path).to_owned(),
            provider: (*provider).to_owned(),
            name: None,
            triggers: Vec::new(),
            jobs: Vec::new(),
            runs_frob: false,
            problem: None,
        })
        .collect()
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
// frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
/// The root `Cargo.toml` `[workspace]`, its `members` minus `exclude`.
fn cargo_workspace(root: &Path) -> Option<WorkspaceInfo> {
    let table: toml::Table = read_manifest(&root.join("Cargo.toml"), gob_fs::MAX_CONFIG_BYTES)?
        .parse()
        .ok()?;
    let ws = table.get("workspace")?.as_table()?;
    let excluded = toml_strings(ws.get("exclude"));
    let members = expand_members(root, &toml_strings(ws.get("members")), "Cargo.toml")
        .into_iter()
        .filter(|m| !excluded.contains(m))
        .collect();
    Some(WorkspaceInfo {
        kind: "cargo".to_owned(),
        manifest: "Cargo.toml".to_owned(),
        members,
    })
}

/// The strings of a TOML array value (empty for anything else).
fn toml_strings(value: Option<&toml::Value>) -> Vec<String> {
    value
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// The root `package.json` `workspaces` (an array, or `{ "packages": [...] }`).
fn npm_workspace(root: &Path) -> Option<WorkspaceInfo> {
    let json = package_json(&root.join("package.json"))?;
    let ws = json.get("workspaces")?;
    let list = ws.get("packages").unwrap_or(ws).as_array()?;
    let patterns: Vec<String> = list
        .iter()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    Some(WorkspaceInfo {
        kind: "npm".to_owned(),
        manifest: "package.json".to_owned(),
        members: expand_members(root, &patterns, "package.json"),
    })
}

// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The top-level `packages` strings of `pnpm-workspace.yaml`, `None` when absent or not YAML.
fn pnpm_packages(root: &Path) -> Option<Vec<String>> {
    let text = read_manifest(&root.join("pnpm-workspace.yaml"), gob_fs::MAX_CONFIG_BYTES)?;
    super::workflow_yaml::top_level_strings(&text, "packages").ok()
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
// frob:ticket 01MB6SF7NPGYQ66RVWZSGZ4KX7
/// The workspace `pnpm-workspace.yaml` declares, its members expanded.
fn pnpm_workspace(root: &Path) -> Option<WorkspaceInfo> {
    let patterns = pnpm_packages(root)?;
    Some(WorkspaceInfo {
        kind: "pnpm".to_owned(),
        manifest: "pnpm-workspace.yaml".to_owned(),
        members: expand_members(root, &patterns, "package.json"),
    })
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// Parse the `package.json` at `path`; `None` when absent or not JSON.
pub(crate) fn package_json(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&read_manifest(path, gob_fs::MAX_CONFIG_BYTES)?).ok()
}

/// The text of the manifest at `path`, `None` when absent, unreadable, not a regular file or over `cap` bytes.
///
/// A repository decides what sits at a manifest name, so a link to a device or a huge file must not hang or exhaust `init`.
// frob:ticket 01M9GMWJP2SKMV0VXN229TDEDM
fn read_manifest(path: &Path, cap: u64) -> Option<String> {
    gob_fs::read_regular_capped(path, cap).ok().flatten()
}

/// How one workspace pattern becomes members.
#[derive(Debug, PartialEq, Eq)]
enum Pattern<'a> {
    /// `dir/*`: the subdirectories of `dir` that hold the marker.
    Children(&'a str),
    /// Kept as written (a `**`, a negation), so the report never claims a member it did not see.
    Verbatim(&'a str),
    /// A literal path: a member when it holds the marker.
    Literal(&'a str),
}

// frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
/// Decide what kind of pattern `pattern` is (already trimmed of `./` and a trailing `/`).
fn classify(pattern: &str) -> Pattern<'_> {
    match pattern.strip_suffix("/*") {
        Some(dir) if !dir.contains('*') => Pattern::Children(dir),
        _ if pattern.contains('*') || pattern.starts_with('!') => Pattern::Verbatim(pattern),
        _ => Pattern::Literal(pattern),
    }
}

// frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
/// Expand workspace `patterns` into member directories holding `marker`.
///
/// A literal path is a member when it holds `marker`; `dir/*` lists the subdirectories of `dir` that do. Any
/// other pattern (a `**`, a negation) is kept as written, so the report never claims a member it did not see.
/// The pattern kind is decided by [`classify`]; this only reads the directories that kind names.
fn expand_members(root: &Path, patterns: &[String], marker: &str) -> Vec<String> {
    let mut out = Vec::new();
    for pattern in patterns {
        let kind = classify(pattern.trim_start_matches("./").trim_end_matches('/'));
        out.extend(kind.verbatim().map(str::to_owned));
        out.extend(
            kind.children_of()
                .into_iter()
                .flat_map(|dir| child_members(root, dir, marker)),
        );
        out.extend(
            kind.literal()
                .filter(|p| root.join(p).join(marker).is_file())
                .map(str::to_owned),
        );
    }
    out.sort();
    out.dedup();
    out
}

impl<'a> Pattern<'a> {
    // frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
    /// The text to report as written, for a pattern that is not expanded.
    fn verbatim(&self) -> Option<&'a str> {
        match self {
            Pattern::Verbatim(p) => Some(p),
            _ => None,
        }
    }

    // frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
    /// The directory whose subdirectories are the candidate members, for a `dir/*` pattern.
    fn children_of(&self) -> Option<&'a str> {
        match self {
            Pattern::Children(dir) => Some(dir),
            _ => None,
        }
    }

    // frob:ticket 01M9CAHE1G83TGMZHVAYHXACME
    /// The path to test for the marker, for a literal pattern.
    fn literal(&self) -> Option<&'a str> {
        match self {
            Pattern::Literal(p) => Some(p),
            _ => None,
        }
    }
}

/// The subdirectories `dir/<name>` of `root` that hold `marker`.
fn child_members(root: &Path, dir: &str, marker: &str) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(dir)) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.path().join(marker).is_file())
        .filter_map(|e| gob_path::exact_text(&e.file_name()).map(str::to_owned))
        .map(|n| format!("{dir}/{n}"))
        .collect()
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
/// Whether `package.json` at `path` declares `name` among its dependencies or devDependencies.
pub(crate) fn declares_dependency(path: &Path, name: &str) -> bool {
    let Some(json) = package_json(path) else {
        return false;
    };
    ["dependencies", "devDependencies", "peerDependencies"]
        .iter()
        .any(|section| json.get(section).and_then(|d| d.get(name)).is_some())
}

// frob:ticket 01M9BTVC8W2DCPP6CZTE6175HD
// frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
/// The one-line-per-finding text of what was detected, for the human report.
pub fn summary_lines(found: &Detected) -> Vec<String> {
    let ci = found.ci.iter().map(|c| match &c.problem {
        Some(why) => format!("CI: {} ({}) kept as is; {why}", c.path, c.provider),
        None if c.runs_frob => format!(
            "CI: {} ({}) already runs frob; left alone",
            c.path, c.provider
        ),
        None => format!("CI: {} ({}) found; left alone", c.path, c.provider),
    });
    let ws = found.workspaces.iter().map(|w| {
        format!(
            "workspace: {} {} with {} member(s)",
            w.kind,
            w.manifest,
            w.members.len()
        )
    });
    ci.chain(ws).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // frob:ticket 01M9GMWJP2SKMV0VXN229TDEDM
    // frob:tests crates/frob/src/init/detect.rs::read_manifest
    #[test]
    fn a_manifest_over_the_cap_or_that_is_a_directory_reads_as_absent() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("package.json");
        std::fs::write(&file, "0123456789").unwrap();
        assert_eq!(read_manifest(&file, 100).as_deref(), Some("0123456789"));
        assert_eq!(read_manifest(&file, 4), None);
        let folder = dir.path().join("Cargo.toml");
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(read_manifest(&folder, 100), None);
    }

    // frob:ticket 01M9QFJY82D6M52RMP6WZB5TPA
    // frob:tests crates/frob/src/init/detect.rs::summary_lines
    #[test]
    fn the_summary_has_one_line_per_ci_file_and_workspace() {
        let ci = |path: &str, runs_frob: bool, problem: Option<&str>| CiConfig {
            path: path.to_owned(),
            provider: "github-actions".to_owned(),
            name: None,
            triggers: Vec::new(),
            jobs: Vec::new(),
            runs_frob,
            problem: problem.map(str::to_owned),
        };
        let found = Detected {
            ci: vec![
                ci("a.yml", false, Some("bad yaml")),
                ci("b.yml", true, None),
                ci("c.yml", false, None),
            ],
            workspaces: vec![WorkspaceInfo {
                kind: "cargo".to_owned(),
                manifest: "Cargo.toml".to_owned(),
                members: vec!["x".to_owned(), "y".to_owned()],
            }],
        };
        assert_eq!(
            summary_lines(&found),
            [
                "CI: a.yml (github-actions) kept as is; bad yaml",
                "CI: b.yml (github-actions) already runs frob; left alone",
                "CI: c.yml (github-actions) found; left alone",
                "workspace: cargo Cargo.toml with 2 member(s)",
            ]
        );
    }

    /// Write `text` at `rel` under `root`, creating directories.
    fn put(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    // frob:tests crates/frob/src/init/detect.rs::classify
    #[test]
    fn a_workspace_pattern_is_classified_without_touching_the_disk() {
        assert_eq!(classify("apps/*"), Pattern::Children("apps"));
        assert_eq!(classify("apps/**"), Pattern::Verbatim("apps/**"));
        assert_eq!(classify("!apps/x"), Pattern::Verbatim("!apps/x"));
        assert_eq!(classify("tools/cli"), Pattern::Literal("tools/cli"));
    }

    // frob:tests crates/frob/src/init/detect.rs::detect
    #[test]
    fn a_workflow_is_summarised_and_a_broken_one_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            ".github/workflows/ci.yml",
            "name: CI\non: push\njobs:\n  t:\n    steps:\n      - run: frob check\n",
        );
        put(dir.path(), ".github/workflows/bad.yml", "- a\n- b\n");
        let found = detect(dir.path());
        let paths: Vec<_> = found.ci.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(
            paths,
            [".github/workflows/bad.yml", ".github/workflows/ci.yml"]
        );
        assert!(found.ci[0].problem.is_some());
        assert!(found.ci[1].runs_frob);
        assert_eq!(found.ci[1].name.as_deref(), Some("CI"));
    }

    // frob:tests crates/frob/src/init/detect.rs::cargo_workspace
    #[test]
    fn cargo_members_expand_and_honour_exclude() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/*\", \"tools/x\"]\nexclude = [\"crates/b\"]\n",
        );
        for m in ["crates/a", "crates/b", "tools/x"] {
            put(dir.path(), &format!("{m}/Cargo.toml"), "[package]\n");
        }
        let ws = cargo_workspace(dir.path()).unwrap();
        assert_eq!(ws.members, ["crates/a", "tools/x"]);
    }

    // frob:tests crates/frob/src/init/detect.rs::npm_workspace
    #[test]
    fn npm_workspaces_read_both_json_shapes() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "package.json",
            r#"{"workspaces":{"packages":["p/*"]}}"#,
        );
        put(dir.path(), "p/one/package.json", "{}");
        assert_eq!(npm_workspace(dir.path()).unwrap().members, ["p/one"]);
        put(dir.path(), "package.json", r#"{"workspaces":["p/one"]}"#);
        assert_eq!(npm_workspace(dir.path()).unwrap().members, ["p/one"]);
    }

    // frob:tests crates/frob/src/init/detect.rs::pnpm_workspace
    #[test]
    fn pnpm_packages_come_from_the_yaml() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "pnpm-workspace.yaml",
            "packages:\n  - \"apps/*\"\n",
        );
        put(dir.path(), "apps/web/package.json", "{}");
        let ws = pnpm_workspace(dir.path()).unwrap();
        assert_eq!(
            (ws.kind.as_str(), ws.members),
            ("pnpm", vec!["apps/web".to_owned()])
        );
    }

    // frob:tests crates/frob/src/init/detect.rs::declares_dependency
    #[test]
    fn a_dependency_is_read_from_the_manifest_keys() {
        let dir = tempfile::tempdir().unwrap();
        put(
            dir.path(),
            "package.json",
            r#"{"devDependencies":{"eslint":"9"},"scripts":{"x":"eslint-foo"}}"#,
        );
        let path = dir.path().join("package.json");
        assert!(declares_dependency(&path, "eslint"));
        assert!(!declares_dependency(&path, "eslint-foo"));
    }

    // frob:tests crates/frob/src/init/detect.rs::detect
    #[test]
    fn an_empty_repository_detects_nothing() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(detect(dir.path()), Detected::default());
    }
}
