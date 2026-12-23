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
///
/// `.grimble/vet-ran` is the local marker `grimble vet` leaves once it ran, so vetting without an
/// advisory snapshot still answers the gap.
const VET_MARKERS: &[&str] = &[
    "grimble-vet.toml",
    ".grimble/vet.toml",
    ".grimble/vet-meta.toml",
    ".grimble/advisory-db",
    ".grimble/vet-ran",
];

/// Root files that declare a project in a language grimble models: `ADOPT001` speaks on one whatever the file count.
const MANIFESTS: &[&str] = &["Cargo.toml", "package.json", "go.mod", "pyproject.toml"];

/// Directories never counted (dependencies and build output).
const SKIP_DIRS: &[&str] = &["vendor", ".venv", "dist", "build", "out"];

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
    // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
    /// A gap of `rule` that saw `fact` and offers `command`, taught by `<product> tutorial <topic>`.
    #[must_use]
    pub fn new(
        rule: &str,
        fact: String,
        command: RemedyCommand,
        product: &str,
        topic: &str,
    ) -> Self {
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

/// The rule id of the setup gap: the repository is not ready for frob yet.
pub const SETUP_RULE: &str = "ADOPT000";

/// How far the repository is set up for frob: the first missing piece, in the order later ones need it.
///
/// Only `next` reads it (through gix, no process): `frob check` refuses with `E-NO-CONFIG` before
/// any gap could be reported, so the setup gap never enters the check document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setup {
    /// The directory is not inside a git repository.
    NoRepo,
    /// git has no `user.name` (and so no full commit identity).
    NoName,
    /// git has a name but no `user.email`.
    NoEmail,
    /// `HEAD` resolves to no commit.
    NoCommit,
    /// There is no `frob.toml` at the root.
    NoConfig,
    /// Nothing is missing.
    Ready,
}

impl Setup {
    // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
    /// Read how far the repository at `root` is set up.
    #[must_use]
    pub fn read(root: &Path) -> Self {
        let state = match gob_git::Repo::discover(root) {
            Err(_) => Self::NoRepo,
            Ok(repo) if repo.config_user().is_none() => {
                if repo.config_value("user.name").is_none() {
                    Self::NoName
                } else {
                    Self::NoEmail
                }
            }
            Ok(repo) if !repo.head().is_ok_and(|h| h.oid.is_some()) => Self::NoCommit,
            Ok(_) if !root.join("frob.toml").is_file() => Self::NoConfig,
            Ok(_) => Self::Ready,
        };
        tracing::debug!(?state, "setup read");
        state
    }
}

// frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
/// `ADOPT000`: the command for the first missing piece of setup, or `None` when the repository is ready.
///
/// One piece at a time, in the order the later ones need the earlier, so each command run moves
/// the answer forward and `next` never repeats a step whose fact did not change.
#[must_use]
pub fn setup_gap(setup: &Setup) -> Option<Gap> {
    let (fact, command) = match setup {
        Setup::NoRepo => (
            "this directory is not a git repository; frob keeps its tickets and gates in git",
            RemedyCommand::new("git", "init"),
        ),
        Setup::NoName => (
            "git has no user.name, so no commit can be made",
            RemedyCommand::new("git", "config")
                .arg("user.name")
                .arg("<name>"),
        ),
        Setup::NoEmail => (
            "git has no user.email, so no commit can be made",
            RemedyCommand::new("git", "config")
                .arg("user.email")
                .arg("<email>"),
        ),
        Setup::NoCommit => (
            "the repository has no commit yet; tickets, work branches and landing need one",
            RemedyCommand::new("git", "commit")
                .switch("allow-empty")
                .flag("message", "start"),
        ),
        Setup::NoConfig => (
            "no frob.toml: frob is not set up in this repository",
            RemedyCommand::new("frob", "init"),
        ),
        Setup::Ready => return None,
    };
    Some(Gap::new(
        SETUP_RULE,
        fact.to_owned(),
        command,
        "frob",
        "first",
    ))
}

// frob:ticket 01MA567V9PQ0KZY3ARC2VS2NWF
/// True when some CI workflow in `workflows` runs `frob check`: the `ci.runs_check` ladder predicate and the absence `ADOPT004` names.
#[must_use]
pub fn runs_frob_check(workflows: &[(String, String)]) -> bool {
    workflows
        .iter()
        .any(|(_, text)| text.contains("frob check"))
}

/// The path and text of every `.yml` or `.yaml` file directly under `.github/workflows`, sorted.
#[must_use]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the workflow files and frob.toml directly: the gap detectors run beside the walk, not as a rule"
)]
pub fn read_workflows(root: &Path) -> Vec<(String, String)> {
    let dir = root.join(".github/workflows");
    let Ok(entries) = gob_fs::dir_entries(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = entries
        .into_iter()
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
// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
/// `ADOPT001`: a project manifest or enough code, and neither a `.grmb` model nor a `grimble.toml`.
fn adopt001(facts: &Facts) -> Option<Gap> {
    let code = with_extension(&facts.files, CODE_EXTENSIONS);
    let modelled = facts
        .files
        .iter()
        .any(|f| extension(f) == "grmb" || f == "grimble.toml" || f.ends_with("/grimble.toml"));
    let manifest = MANIFESTS.iter().find(|m| facts.has_file(m));
    if modelled || (code.len() < MIN_CODE_FILES && manifest.is_none()) {
        return None;
    }
    let counts = if code.is_empty() {
        String::new()
    } else {
        format!(" ({})", extension_counts(&code))
    };
    let seen = match manifest {
        Some(m) => format!("{m} and {} source files{counts}", code.len()),
        None => format!("{} source files{counts}", code.len()),
    };
    Some(Gap::new(
        "ADOPT001",
        format!("{seen}, no .grmb model and no grimble.toml"),
        RemedyCommand::new("frob", "init").flag("with", "grimble"),
        "grimble",
        "first",
    ))
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
// frob:ticket 01MA5Z1600T0ZBZGRNV9S5901M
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
        "vet",
    ))
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
// frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
// frob:ticket 01MA5Z1600T0ZBZGRNV9S5901M
/// `ADOPT004`: CI workflows, and no step that runs `frob check`; `frob next --ci` prints the step to add.
fn adopt004(facts: &Facts) -> Option<Gap> {
    if facts.workflows.is_empty() || runs_frob_check(&facts.workflows) {
        return None;
    }
    Some(Gap::new(
        "ADOPT004",
        format!(
            "{} CI workflow file(s) under .github/workflows, none runs `frob check`",
            facts.workflows.len()
        ),
        RemedyCommand::new("frob", "next").switch("ci"),
        "frob",
        "ci",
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

/// `floor(log2(n))` of `n` (0 for 0 and 1): a count's order of magnitude, so a bucket changes when a count doubles.
fn magnitude(n: usize) -> u32 {
    n.checked_ilog2().unwrap_or(0)
}

// frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
/// The input bucket of detector `rule` over `facts`, as the fingerprint a dismissal pins (adoption.md section 5).
///
/// A bucket is coarse on purpose: file counts move by order of magnitude (a repository that doubles
/// its code is news, one new file is not), and the lockfile and workflow lists move by name. The
/// digest is `blake3(rule NUL bucket)`; a rule with no input of its own hashes its id alone.
#[must_use]
pub fn bucket_fingerprint(rule: &str, facts: &Facts) -> String {
    let bucket = match rule {
        "ADOPT001" => format!(
            "code:{}",
            magnitude(with_extension(&facts.files, CODE_EXTENSIONS).len())
        ),
        "ADOPT003" => format!(
            "lock:{}",
            LOCKFILES
                .iter()
                .filter(|l| facts.has_file(l))
                .copied()
                .collect::<Vec<_>>()
                .join(",")
        ),
        "ADOPT004" => format!(
            "ci:{}",
            facts
                .workflows
                .iter()
                .map(|(n, _)| n.as_str())
                .collect::<Vec<_>>()
                .join(",")
        ),
        "ADOPT007" => format!(
            "design:{}",
            magnitude(with_extension(&facts.files, DESIGN_EXTENSIONS).len())
        ),
        _ => String::new(),
    };
    blake3::hash(format!("{rule}\0{bucket}").as_bytes())
        .to_hex()
        .to_string()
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
/// The rule ids `[rules.<ID>] severity = "off"` (or `disabled = true`) switched off in any of the `configs` files at `root`.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the workflow files and the config files directly: the gap detectors run beside the walk, not as a rule"
)]
fn switched_off(root: &Path, configs: &[&str]) -> BTreeSet<String> {
    configs
        .iter()
        .filter_map(|name| std::fs::read_to_string(root.join(name)).ok())
        .filter_map(|text| gob_rules::RuleSettings::from_toml(&text).ok())
        .flat_map(|s| s.disabled)
        .collect()
}

// frob:ticket 01MA2PVP30P9554QMYEJ5AB8C0
/// The gaps of the repository at `root`: read-only, no network, no process.
///
/// `configs` names the config files (`frob.toml` for frob, plus `grimble.toml` or `crunk.toml` for
/// those products) whose `[rules.ADOPT...]` switches silence a gap.
#[must_use]
pub fn detect(root: &Path, configs: &[&str]) -> Vec<Gap> {
    let facts = Facts::collect(root);
    let gaps = detect_from(&facts, &switched_off(root, configs));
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

    fn at_files(n: usize) -> String {
        bucket_fingerprint(
            "ADOPT001",
            &Facts {
                files: rust_files(n),
                ..Facts::default()
            },
        )
    }

    fn at_workflows(names: &[&str]) -> String {
        bucket_fingerprint(
            "ADOPT004",
            &Facts {
                workflows: names
                    .iter()
                    .map(|n| ((*n).to_owned(), String::new()))
                    .collect(),
                ..Facts::default()
            },
        )
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/gob-check/src/adoption.rs::bucket_fingerprint
    #[test]
    fn a_file_bucket_moves_on_a_doubling_not_on_one_file() {
        assert_eq!(at_files(8), at_files(9));
        assert_ne!(at_files(8), at_files(16));
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/gob-check/src/adoption.rs::bucket_fingerprint
    #[test]
    fn a_workflow_bucket_moves_on_a_new_name() {
        assert_eq!(at_workflows(&["a.yml"]), at_workflows(&["a.yml"]));
        assert_ne!(at_workflows(&["a.yml"]), at_workflows(&["a.yml", "b.yml"]));
    }

    // frob:ticket 01MAH1FX7SERRSB9Z7QG4HZ8V8
    // frob:tests crates/gob-check/src/adoption.rs::bucket_fingerprint
    #[test]
    fn buckets_of_different_rules_differ() {
        assert_ne!(
            at_files(8),
            bucket_fingerprint("ADOPT007", &Facts::default())
        );
    }

    // frob:tests crates/gob-check/src/adoption.rs::adopt001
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
        assert_eq!(gaps[0].run, "frob init --with grimble");
        assert_eq!(gaps[0].topic.render(), "grimble tutorial first");
    }

    // frob:tests crates/gob-check/src/adoption.rs::adopt001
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

    // frob:ticket 01MA5YTQZEBNDMWWPB52CKJ3GH
    // frob:tests crates/gob-check/src/adoption.rs::adopt001
    #[test]
    fn a_manifest_speaks_for_a_tiny_project() {
        for manifest in MANIFESTS {
            let mut f = facts(&[manifest, "index.js"]);
            assert_eq!(ids(&f), ["ADOPT001"], "{manifest}");
            f.files.push("design/model.grmb".to_owned());
            assert!(ids(&f).is_empty(), "{manifest}");
        }
        let bare = detect_from(&facts(&["Cargo.toml"]), &BTreeSet::new());
        assert_eq!(
            bare[0].fact,
            "Cargo.toml and 0 source files, no .grmb model and no grimble.toml"
        );
        assert!(
            ids(&facts(&["sub/Cargo.toml"])).is_empty(),
            "only a root manifest"
        );
    }

    /// A root `Cargo.lock` with one vetting marker present.
    fn lockfile_with_marker(marker: &str) -> Facts {
        let mut f = facts(&["Cargo.lock"]);
        f.markers.insert(marker.to_owned());
        f
    }

    // frob:tests crates/gob-check/src/adoption.rs::adopt003
    #[test]
    fn a_lockfile_without_vetting_is_a_gap() {
        assert_eq!(ids(&facts(&["Cargo.lock"])), ["ADOPT003"]);
    }

    // frob:tests crates/gob-check/src/adoption.rs::adopt003
    #[test]
    fn a_vet_config_answers_the_lockfile_gap() {
        assert!(ids(&lockfile_with_marker("grimble-vet.toml")).is_empty());
    }

    // frob:tests crates/gob-check/src/adoption.rs::adopt003
    #[test]
    fn the_marker_grimble_vet_leaves_answers_the_lockfile_gap() {
        assert!(ids(&lockfile_with_marker(".grimble/vet-ran")).is_empty());
    }

    // frob:tests crates/gob-check/src/adoption.rs::adopt003
    #[test]
    fn a_nested_lockfile_is_no_gap() {
        assert!(ids(&facts(&["crates/x/Cargo.lock"])).is_empty());
    }

    // frob:tests crates/gob-check/src/adoption.rs::adopt004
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

    // frob:tests crates/gob-check/src/adoption.rs::adopt007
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

    // frob:tests crates/gob-check/src/adoption.rs::detect_from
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

    /// The `run` of the setup gap of each state, in the order setup asks for them.
    fn setup_runs() -> Vec<Option<String>> {
        [
            Setup::NoRepo,
            Setup::NoName,
            Setup::NoEmail,
            Setup::NoCommit,
            Setup::NoConfig,
            Setup::Ready,
        ]
        .iter()
        .map(|s| setup_gap(s).map(|g| g.run))
        .collect()
    }

    // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
    // frob:tests crates/gob-check/src/adoption.rs::setup_gap
    #[test]
    fn setup_asks_for_one_missing_piece_at_a_time_in_order() {
        let runs = setup_runs();
        assert_eq!(runs[0].as_deref(), Some("git init"));
        assert!(
            runs[1]
                .as_ref()
                .is_some_and(|r| r.starts_with("git config user.name "))
        );
        assert!(
            runs[2]
                .as_ref()
                .is_some_and(|r| r.starts_with("git config user.email "))
        );
        assert_eq!(
            runs[3].as_deref(),
            Some("git commit --allow-empty --message start")
        );
        assert_eq!(runs[4].as_deref(), Some("frob init"));
        assert_eq!(runs[5], None);
    }

    // frob:ticket 01MA5YTQ47BC5V3CD5YS4Z64F9
    // frob:tests crates/gob-check/src/adoption.rs::setup_gap
    #[test]
    fn a_setup_gap_is_adopt000_and_points_at_the_first_tutorial() {
        let gap = setup_gap(&Setup::NoRepo).expect("gap");
        assert_eq!(
            (gap.rule.as_str(), gap.topic.render()),
            ("ADOPT000", "frob tutorial first".to_owned())
        );
    }

    // frob:tests crates/gob-check/src/adoption.rs::Setup.read
    #[test]
    fn setup_reads_a_plain_directory_as_not_ready() {
        let dir = tempfile::tempdir().expect("tempdir");
        // A temp dir may sit inside some repository on a developer machine; it is never ready.
        assert_ne!(Setup::read(dir.path()), Setup::Ready);
    }

    // frob:tests crates/gob-check/src/adoption.rs::detect
    #[test]
    fn detect_reads_a_repository_and_honours_the_off_switch() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        std::fs::write(root.join("Cargo.lock"), "").expect("lock");
        std::fs::create_dir_all(root.join(".github/workflows")).expect("mkdir");
        std::fs::write(root.join(".github/workflows/ci.yml"), "run: make\n").expect("wf");
        let rules: Vec<String> = detect(root, &["frob.toml"])
            .into_iter()
            .map(|g| g.rule)
            .collect();
        assert_eq!(rules, ["ADOPT003", "ADOPT004"]);
        std::fs::write(
            root.join("frob.toml"),
            "[rules.ADOPT003]\nseverity = \"off\"\n",
        )
        .expect("config");
        let rules: Vec<String> = detect(root, &["frob.toml"])
            .into_iter()
            .map(|g| g.rule)
            .collect();
        assert_eq!(rules, ["ADOPT004"]);
    }
}
