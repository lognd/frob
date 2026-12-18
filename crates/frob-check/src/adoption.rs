//! Adoption gaps: what the tools notice about a repository that did not opt in (`docs/design/shared/adoption.md`, slice AD1).
//!
//! A **gap** is a guess about what the owner needs, so it is never a finding: it has a rule id in
//! the `ADOPT` family and a page, but no severity, and it travels in the `next` array of the check
//! document, never in `findings`. It never fails a build, is never baselined and is never counted
//! by `fail_on`. Each gap carries the fact seen, the exact command to run and a tutorial topic.
//!
//! Detectors are pure functions of [`Facts`]: file names, a few marker files and the CI workflow
//! text. Nothing is parsed, nothing is spawned and the network is not touched.

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0

use std::collections::BTreeSet;
use std::path::Path;

use gob_diagnostics::RemedyCommand;
use schemars::JsonSchema;
use serde::Serialize;

/// The `class` every entry of `next` carries: a gap is a class of its own, not a severity.
pub const GAP_CLASS: &str = "gap";

/// Source files an `ADOPT001` gap needs before it speaks (a tiny repository is not nagged).
pub const MIN_CODE_FILES: usize = 5;

/// Design files (`.css`, `.tsx`) an `ADOPT007` gap needs before it speaks.
pub const MIN_DESIGN_FILES: usize = 3;

/// Extensions of code in a language frob and grimble model.
const CODE_EXTENSIONS: &[&str] = &[
    "rs", "py", "js", "jsx", "ts", "tsx", "go", "java", "kt", "cs", "c", "cpp", "rb",
];

/// Extensions of UI design files.
const DESIGN_EXTENSIONS: &[&str] = &["css", "tsx"];

/// Lockfiles `grimble vet` can read.
const LOCKFILES: &[&str] = &["Cargo.lock"];

/// Marker files whose presence means dependency vetting was requested or recorded.
const VET_MARKERS: &[&str] = &[
    "grimble-vet.toml",
    ".grimble/vet.toml",
    ".grimble/vet-meta.toml",
    ".grimble/advisory-db",
];

/// Directories never counted (dependencies and build output).
const SKIP_DIRS: &[&str] = &["vendor", ".venv", "dist", "build", "out"];

/// No `.grmb` model and no `grimble.toml`, though the repository holds code.
///
/// A gap, not a finding: the owner may use only frob, so a missing model never fails a build.
/// The detector counts files of a supported language and looks for a model by name.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT001",
    slug = "no-model",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt001;

/// A lockfile exists but no dependency vetting was requested or recorded.
///
/// A gap, not a finding. It speaks when a `Cargo.lock` is present and none of `grimble-vet.toml`,
/// `.grimble/vet.toml`, `.grimble/vet-meta.toml` or `.grimble/advisory-db` exists.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT003",
    slug = "no-dependency-vetting",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt003;

/// A CI workflow exists but no step runs `frob check`.
///
/// A gap, not a finding. It speaks when `.github/workflows` holds workflow files and none of
/// them contains the text `frob check`; the command offered is the step to add.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT004",
    slug = "ci-without-check",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt004;

/// UI design files exist but there is no `crunk.toml`.
///
/// A gap, not a finding. It speaks when at least three `.css` or `.tsx` files exist and the
/// repository root has no `crunk.toml`.
#[derive(Debug, Clone, Copy, Default, gob_rules::Rule)]
#[rule(
    id = "ADOPT007",
    slug = "no-design-checks",
    family = "ADOPT",
    severity = Unresolved,
    tier = Universal,
    scope = Repo,
    fix = Manual,
    version = 1
)]
pub struct Adopt007;

/// A tutorial topic a gap points the reader at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Topic {
    /// Product whose `tutorial` verb teaches it.
    pub product: String,
    /// Topic id, as in `<product> tutorial <id>`.
    pub id: String,
}

impl Topic {
    /// The command that opens the topic.
    #[must_use]
    pub fn render(&self) -> String {
        format!("{} tutorial {}", self.product, self.id)
    }
}

/// One adoption gap: an entry of the `next` array of the check document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Gap {
    /// Always `gap`: the class that keeps it out of `findings` and out of every gate.
    pub class: String,
    /// The `ADOPT` rule id; `frob explain <id>` is its page.
    pub rule: String,
    /// What was seen, as a sentence.
    pub fact: String,
    /// The command to run, structured so a test can prove the verb and its flags exist.
    pub command: RemedyCommand,
    /// The command as the text a person pastes.
    pub run: String,
    /// The tutorial topic that teaches it.
    pub topic: Topic,
}

impl Gap {
    fn new(rule: &str, fact: String, command: RemedyCommand, product: &str, topic: &str) -> Self {
        Self {
            class: GAP_CLASS.to_owned(),
            rule: rule.to_owned(),
            fact,
            run: command.render(),
            command,
            topic: Topic {
                product: product.to_owned(),
                id: topic.to_owned(),
            },
        }
    }
}

/// What the detectors read: names only, plus the text of the CI workflows.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// Every walked file path, relative and forward-slash separated.
    pub files: Vec<String>,
    /// Marker files that exist on disk (some live in directories the walk prunes).
    pub markers: BTreeSet<String>,
    /// The text of each file under `.github/workflows`, with its path.
    pub workflows: Vec<(String, String)>,
}

impl Facts {
    /// Read the facts of the repository at `root`: a path walk, a few `exists` checks, the workflow files.
    #[must_use]
    pub fn collect(root: &Path) -> Self {
        let config = gob_walk::WalkConfig::source_scan(SKIP_DIRS);
        let files = match gob_walk::walk_paths(root, &config) {
            Ok(walk) => walk.files.into_iter().map(|f| f.path).collect(),
            Err(e) => {
                tracing::warn!(error = %e, "adoption: path walk failed; no gaps reported");
                Vec::new()
            }
        };
        let markers = VET_MARKERS
            .iter()
            .filter(|m| root.join(m).exists())
            .map(|m| (*m).to_owned())
            .collect();
        Self {
            files,
            markers,
            workflows: read_workflows(root),
        }
    }

    fn has_file(&self, name: &str) -> bool {
        self.files.iter().any(|f| f == name)
    }
}

/// The path and text of every `.yml` or `.yaml` file directly under `.github/workflows`, sorted.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the workflow files and frob.toml directly: the gap detectors run beside the walk, not as a rule"
)]
fn read_workflows(root: &Path) -> Vec<(String, String)> {
    let dir = root.join(".github/workflows");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_owned();
            let is_workflow = Path::new(&name)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("yml") || x.eq_ignore_ascii_case("yaml"));
            let text = if is_workflow {
                std::fs::read_to_string(e.path()).ok()?
            } else {
                return None;
            };
            Some((format!(".github/workflows/{name}"), text))
        })
        .collect();
    out.sort();
    out
}

/// The lowercase extension of `path`, or `""`.
fn extension(path: &str) -> &str {
    path.rsplit_once('.')
        .map_or("", |(_, ext)| ext)
        .trim_end_matches('/')
}

/// The files whose extension is one of `exts`, case ignored.
fn with_extension<'a>(files: &'a [String], exts: &[&str]) -> Vec<&'a String> {
    files
        .iter()
        .filter(|f| exts.iter().any(|e| extension(f).eq_ignore_ascii_case(e)))
        .collect()
}

/// `47 .rs, 3 .py`: the counts per extension, most files first, ties by name.
fn extension_counts(files: &[&String]) -> String {
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for f in files {
        *counts.entry(extension(f).to_ascii_lowercase()).or_default() += 1;
    }
    let mut rows: Vec<(String, usize)> = counts.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows.iter()
        .take(3)
        .map(|(ext, n)| format!("{n} .{ext}"))
        .collect::<Vec<_>>()
        .join(", ")
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// `ADOPT001`: code, and neither a `.grmb` model nor a `grimble.toml`.
fn adopt001(facts: &Facts) -> Option<Gap> {
    let code = with_extension(&facts.files, CODE_EXTENSIONS);
    let modelled = facts
        .files
        .iter()
        .any(|f| extension(f) == "grmb" || f == "grimble.toml" || f.ends_with("/grimble.toml"));
    if code.len() < MIN_CODE_FILES || modelled {
        return None;
    }
    Some(Gap::new(
        "ADOPT001",
        format!(
            "{} source files ({}), no .grmb model and no grimble.toml",
            code.len(),
            extension_counts(&code)
        ),
        RemedyCommand::new("grimble", "init"),
        "grimble",
        "first",
    ))
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// `ADOPT003`: a lockfile, and no vet request or snapshot.
fn adopt003(facts: &Facts) -> Option<Gap> {
    let lock = LOCKFILES.iter().find(|l| facts.has_file(l))?;
    if !facts.markers.is_empty() {
        return None;
    }
    Some(Gap::new(
        "ADOPT003",
        format!("{lock} is present and no dependency vetting is recorded"),
        RemedyCommand::new("grimble", "vet"),
        "grimble",
        "first",
    ))
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// `ADOPT004`: CI workflows, and no step that runs `frob check`.
fn adopt004(facts: &Facts) -> Option<Gap> {
    if facts.workflows.is_empty()
        || facts
            .workflows
            .iter()
            .any(|(_, text)| text.contains("frob check"))
    {
        return None;
    }
    Some(Gap::new(
        "ADOPT004",
        format!(
            "{} CI workflow file(s) under .github/workflows, none runs `frob check`",
            facts.workflows.len()
        ),
        RemedyCommand::new("frob", "check"),
        "frob",
        "first",
    ))
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// `ADOPT007`: UI design files, and no `crunk.toml`.
fn adopt007(facts: &Facts) -> Option<Gap> {
    let design = with_extension(&facts.files, DESIGN_EXTENSIONS);
    if design.len() < MIN_DESIGN_FILES || facts.has_file("crunk.toml") {
        return None;
    }
    Some(Gap::new(
        "ADOPT007",
        format!(
            "{} design files ({}), no crunk.toml",
            design.len(),
            extension_counts(&design)
        ),
        RemedyCommand::new("crunk", "init"),
        "crunk",
        "first",
    ))
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// Every gap `facts` shows, in rule order, minus the ids in `off`.
#[must_use]
pub fn detect_from(facts: &Facts, off: &BTreeSet<String>) -> Vec<Gap> {
    let detectors: [fn(&Facts) -> Option<Gap>; 4] = [adopt001, adopt003, adopt004, adopt007];
    detectors
        .iter()
        .filter_map(|d| d(facts))
        .filter(|g| !off.contains(&g.rule))
        .collect()
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// The rule ids `[rules.<ID>] severity = "off"` (or `disabled = true`) switched off in `frob.toml`.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the workflow files and frob.toml directly: the gap detectors run beside the walk, not as a rule"
)]
fn switched_off(root: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(root.join("frob.toml"))
        .ok()
        .and_then(|text| gob_rules::RuleSettings::from_toml(&text).ok())
        .map(|s| s.disabled)
        .unwrap_or_default()
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// The gaps of the repository at `root`: read-only, no network, no process.
#[must_use]
pub fn detect(root: &Path) -> Vec<Gap> {
    let facts = Facts::collect(root);
    let gaps = detect_from(&facts, &switched_off(root));
    tracing::debug!(
        gaps = gaps.len(),
        files = facts.files.len(),
        "adoption gaps"
    );
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(files: &[&str]) -> Facts {
        Facts {
            files: files.iter().map(|f| (*f).to_owned()).collect(),
            ..Facts::default()
        }
    }

    fn rust_files(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("src/m{i}.rs")).collect()
    }

    fn ids(facts: &Facts) -> Vec<String> {
        detect_from(facts, &BTreeSet::new())
            .into_iter()
            .map(|g| g.rule)
            .collect()
    }

    // frob:tests crates/frob-check/src/adoption.rs::adopt001
    #[test]
    fn code_without_a_model_is_a_gap_with_the_counts() {
        let f = Facts {
            files: rust_files(6),
            ..Facts::default()
        };
        let gaps = detect_from(&f, &BTreeSet::new());
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0].class, "gap");
        assert_eq!(
            gaps[0].fact,
            "6 source files (6 .rs), no .grmb model and no grimble.toml"
        );
        assert_eq!(gaps[0].run, "grimble init");
    }

    // frob:tests crates/frob-check/src/adoption.rs::adopt001
    #[test]
    fn a_model_or_a_tiny_repository_silences_adopt001() {
        let mut f = Facts {
            files: rust_files(MIN_CODE_FILES),
            ..Facts::default()
        };
        assert_eq!(ids(&f), ["ADOPT001"]);
        f.files.push("design/model.grmb".to_owned());
        assert!(ids(&f).is_empty());
        let few = Facts {
            files: rust_files(MIN_CODE_FILES - 1),
            ..Facts::default()
        };
        assert!(ids(&few).is_empty());
    }

    // frob:tests crates/frob-check/src/adoption.rs::adopt003
    #[test]
    fn a_lockfile_without_vetting_is_a_gap_until_a_marker_exists() {
        let mut f = facts(&["Cargo.lock"]);
        assert_eq!(ids(&f), ["ADOPT003"]);
        f.markers.insert("grimble-vet.toml".to_owned());
        assert!(ids(&f).is_empty());
        assert!(ids(&facts(&["crates/x/Cargo.lock"])).is_empty());
    }

    // frob:tests crates/frob-check/src/adoption.rs::adopt004
    #[test]
    fn ci_without_a_check_step_is_a_gap() {
        let mut f = Facts {
            workflows: vec![(
                ".github/workflows/ci.yml".to_owned(),
                "run: cargo test".into(),
            )],
            ..Facts::default()
        };
        assert_eq!(ids(&f), ["ADOPT004"]);
        f.workflows.push((
            ".github/workflows/gate.yml".to_owned(),
            "run: frob check --summary".into(),
        ));
        assert!(ids(&f).is_empty());
        assert!(ids(&Facts::default()).is_empty());
    }

    // frob:tests crates/frob-check/src/adoption.rs::adopt007
    #[test]
    fn design_files_without_crunk_toml_are_a_gap() {
        let names = ["a.css", "b.css", "App.tsx"];
        let mut f = facts(&names);
        assert_eq!(ids(&f), ["ADOPT007"]);
        assert_eq!(
            detect_from(&f, &BTreeSet::new())[0].fact,
            "3 design files (2 .css, 1 .tsx), no crunk.toml"
        );
        f.files.push("crunk.toml".to_owned());
        assert!(ids(&f).is_empty());
        assert!(ids(&facts(&["a.css", "b.css"])).is_empty());
    }

    // frob:tests crates/frob-check/src/adoption.rs::detect_from
    #[test]
    fn a_switched_off_rule_is_not_detected_and_output_is_stable() {
        let f = Facts {
            files: ["Cargo.lock", "a.css", "b.css", "c.css"]
                .iter()
                .map(|s| (*s).to_owned())
                .chain(rust_files(7))
                .collect(),
            ..Facts::default()
        };
        assert_eq!(ids(&f), ["ADOPT001", "ADOPT003", "ADOPT007"]);
        let off: BTreeSet<String> = ["ADOPT003".to_owned()].into();
        let rules: Vec<String> = detect_from(&f, &off).into_iter().map(|g| g.rule).collect();
        assert_eq!(rules, ["ADOPT001", "ADOPT007"]);
        assert_eq!(detect_from(&f, &off), detect_from(&f, &off));
    }

    // frob:tests crates/frob-check/src/adoption.rs::detect
    #[test]
    fn detect_reads_a_repository_and_honours_the_off_switch() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        std::fs::write(root.join("Cargo.lock"), "").expect("lock");
        std::fs::create_dir_all(root.join(".github/workflows")).expect("mkdir");
        std::fs::write(root.join(".github/workflows/ci.yml"), "run: make\n").expect("wf");
        let rules: Vec<String> = detect(root).into_iter().map(|g| g.rule).collect();
        assert_eq!(rules, ["ADOPT003", "ADOPT004"]);
        std::fs::write(
            root.join("frob.toml"),
            "[rules.ADOPT003]\nseverity = \"off\"\n",
        )
        .expect("config");
        let rules: Vec<String> = detect(root).into_iter().map(|g| g.rule).collect();
        assert_eq!(rules, ["ADOPT004"]);
    }
}
