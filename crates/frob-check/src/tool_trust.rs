//! Trust for `[[check.tool]]` stages (docs/design/shared/security.md section 2.4, I11).
//!
//! `frob.toml` is repository content, so a stage it declares is unreviewed input. Two modes:
//!
//! - Under `--trust-from REF` a stage runs iff an identical stage (the parsed struct: name, command,
//!   args, parser, env, inputs, timeout, ...) is declared in `frob.toml` at `REF`, read from git objects
//!   and never from the work tree. The binary digest is not consulted and no lock entry is needed, so
//!   a repository's own unchanged stages run on every machine and in CI; an added or edited stage is
//!   untrusted. The user store is not read.
//! - Without it, a stage's program must be granted in the user's trust store at its binary digest
//!   (`frob trust --tools`); nothing is trusted automatically, not even a stage unchanged on the remote.
//!
//! Everything else is Unresolved `untrusted`, never run, and required (it fails the check).

// frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S

use std::path::Path;

pub use gob_check::ToolTrust;
use gob_check::{CheckTable, ToolStage};
use gob_exec::ProcessPack;
use gob_git::Repo;
use gob_trust::{MachineKey, RepoIdentity, TrustStore, Verdict, resolve_key_path};

/// Prefix of the store subject that marks a tool program, so a tool never shadows a pack.
const TOOL_PREFIX: &str = "tool:";

/// The exact command the untrusted message prints for a local grant.
pub const GRANT_COMMAND: &str = "frob trust --tools";

/// The trust-store subject of the tool program `pack` as launched by `stage`: command name, binary
/// digest and the stage's fingerprint (name, args, env, requires, ...).
///
/// A different binary under the same name, or the same program under a stage with other arguments,
/// is a different subject, so a grant for one stage's `sh` never covers another stage's `sh`.
#[must_use]
// frob:ticket 01M8MR4Y16VVTPVP024B0231VX
pub fn tool_subject(stage: &ToolStage, pack: &ProcessPack) -> String {
    format!(
        "{TOOL_PREFIX}{}:{}:{}",
        pack.name,
        pack.digest,
        stage.fingerprint()
    )
}

/// The id of the repository's first root commit, or empty when it cannot be read.
fn root_commit(root: &Path) -> String {
    let spec = gob_git::git_spec(
        root,
        ["rev-list", "--max-parents=0", "HEAD"],
        std::time::Duration::from_secs(10),
    );
    gob_exec::Runner::new(gob_exec::Limits { jobs: 1 })
        .run(&spec)
        .ok()
        .and_then(|o| o.stdout.lines().min().map(str::to_owned))
        .unwrap_or_default()
}

/// The identity the trust store keys grants for the repository at `root`.
#[must_use]
pub fn repo_identity(root: &Path) -> RepoIdentity {
    let remote_url = Repo::discover_shared(root)
        .ok()
        .and_then(|r| r.remote_url("origin"))
        .unwrap_or_default();
    RepoIdentity {
        root: gob_fs::canonical(root).unwrap_or_else(|_| root.to_path_buf()),
        root_commit: root_commit(root),
        remote_url,
    }
}

/// The `[[check.tool]]` stages and the `[check] setup` lines declared in `frob.toml` at `base_ref`, from one read of git objects.
///
/// A missing, unreadable, invalid or over-cap file yields neither, which trusts nothing.
#[must_use]
// frob:ticket 01M91R7D3DAB63GMVHXN21B5RP
pub fn declared_at(root: &Path, base_ref: &str) -> (Vec<ToolStage>, Vec<String>) {
    table_at(root, base_ref)
        .map(|t| (t.tool, t.setup))
        .unwrap_or_default()
}

/// The `[[check.tool]]` stages declared in `frob.toml` at `base_ref`, read from git objects.
///
/// A missing file, an unreadable ref, an invalid file or one over the config read cap yields no
/// stages, which trusts nothing.
#[must_use]
pub fn stages_at(root: &Path, base_ref: &str) -> Vec<ToolStage> {
    table_at(root, base_ref).map(|t| t.tool).unwrap_or_default()
}

/// The `[check] setup` lines declared in `frob.toml` at `base_ref`, read from git objects.
#[must_use]
// frob:ticket 01M8MR4W4BW7TE02BMRZQV2KKE
pub fn setup_at(root: &Path, base_ref: &str) -> Vec<String> {
    table_at(root, base_ref)
        .map(|t| t.setup)
        .unwrap_or_default()
}

/// The `[check]` table of `frob.toml` at `base_ref`; `None` when missing or invalid.
fn table_at(root: &Path, base_ref: &str) -> Option<CheckTable> {
    let Some(bytes) = Repo::discover_shared(root).ok().and_then(|r| {
        r.read_blob_at_capped(base_ref, "frob.toml", gob_fs::MAX_CONFIG_BYTES)
            .ok()
            .flatten()
    }) else {
        tracing::info!(
            base_ref,
            "no frob.toml at the base ref; no tool stage is trusted"
        );
        return None;
    };
    let text = String::from_utf8(bytes).ok()?;
    table_from_toml(&text)
}

fn table_from_toml(text: &str) -> Option<CheckTable> {
    gob_config::ConfigDocument::parse(text, Path::new("frob.toml"))
        .ok()
        .and_then(|d| CheckTable::from_document(&d).ok())
}

/// The `[[check.tool]]` stages in `frob.toml` text; invalid text yields none.
#[must_use]
pub fn stages_from_toml(text: &str) -> Vec<ToolStage> {
    table_from_toml(text).map(|t| t.tool).unwrap_or_default()
}

/// The `[check] setup` stages (one per line) the work tree's `frob.toml` declares.
///
/// # Errors
///
/// The [`gob_config::ConfigError`] when `frob.toml` cannot be read or parsed; a missing file means no stages.
// frob:ticket 01M8MR4W4BW7TE02BMRZQV2KKE
pub fn setup_stages_in_work_tree(root: &Path) -> Result<Vec<ToolStage>, gob_config::ConfigError> {
    CheckTable::load(root, crate::snapshot::PRODUCT).map(|t| {
        t.setup
            .iter()
            .filter_map(|l| ToolStage::for_setup(l))
            .collect()
    })
}

/// The `[[check.tool]]` stages declared in the work tree's `frob.toml`.
///
/// # Errors
///
/// The [`gob_config::ConfigError`] when `frob.toml` cannot be read or parsed; a missing file means no stages.
pub fn stages_in_work_tree(root: &Path) -> Result<Vec<ToolStage>, gob_config::ConfigError> {
    CheckTable::load(root, crate::snapshot::PRODUCT).map(|t| t.tool)
}

/// Every program `stage` may launch: its command and the first word of each prerequisite line.
#[must_use]
pub fn stage_programs(stage: &ToolStage) -> Vec<String> {
    let stage = stage.resolved();
    std::iter::once(stage.command.clone())
        .chain(
            stage
                .requires
                .iter()
                .filter_map(|l| l.split_whitespace().next().map(str::to_owned)),
        )
        .filter(|p| !p.is_empty())
        .collect()
}

/// Where tool programs are trusted from for one run.
#[derive(Debug)]
enum Source {
    /// The user's trust store; `None` when the machine has no key or store, which trusts nothing.
    Store(Option<TrustStore>),
    /// The stages (resolved) declared at the `--trust-from` ref, compared whole.
    BaseRef(Vec<ToolStage>),
}

/// Decides whether a `[[check.tool]]` stage may run its program for this repository.
#[derive(Debug)]
pub struct FrobToolTrust {
    source: Source,
    identity: RepoIdentity,
    now: u64,
}

impl FrobToolTrust {
    /// Trust from the user store at its default location, at `now` (unix seconds).
    ///
    /// A missing key or store trusts nothing; the key is never created by a check run.
    #[must_use]
    pub fn from_user_store(root: &Path, now: u64) -> Self {
        let store = resolve_key_path(|k| std::env::var_os(k))
            .ok()
            .filter(|p| p.is_file())
            .and_then(|p| MachineKey::load_or_create_at(&p).ok())
            .zip(gob_trust::default_store_path().ok())
            .and_then(|(key, path)| TrustStore::open(&path, key).ok());
        tracing::debug!(
            have_store = store.is_some(),
            "tool trust from the user store"
        );
        Self::from_store(store, repo_identity(root), now)
    }

    /// Trust the stages in `declared` and the `setup` lines (those at the `--trust-from` ref); the user store is not read.
    #[must_use]
    // frob:ticket 01M8MR4W4BW7TE02BMRZQV2KKE
    pub fn from_base_ref(root: &Path, declared: &[ToolStage], setup: &[String]) -> Self {
        Self {
            source: Source::BaseRef(
                declared
                    .iter()
                    .map(ToolStage::resolved)
                    .chain(setup.iter().filter_map(|l| ToolStage::for_setup(l)))
                    .collect(),
            ),
            // Base-ref trust never consults the store, so the identity is not worth a repository open and a `git rev-list`.
            identity: RepoIdentity {
                root: root.to_path_buf(),
                root_commit: String::new(),
                remote_url: String::new(),
            },
            now: 0,
        }
    }

    /// Trust from an explicit store, for tests and embedders.
    #[must_use]
    pub fn from_store(store: Option<TrustStore>, identity: RepoIdentity, now: u64) -> Self {
        Self {
            source: Source::Store(store),
            identity,
            now,
        }
    }
}

impl gob_check::ToolTrust for FrobToolTrust {
    fn is_trusted(&self, stage: &ToolStage, pack: &ProcessPack) -> bool {
        match &self.source {
            Source::Store(Some(store)) => matches!(
                store.consult(&self.identity, &tool_subject(stage, pack), self.now),
                Verdict::Trusted(_)
            ),
            Source::Store(None) => false,
            Source::BaseRef(declared) => {
                let stage = stage.resolved();
                declared.contains(&stage)
            }
        }
    }

    fn trust_command(&self, _stage: &ToolStage, _pack: &ProcessPack) -> String {
        match &self.source {
            Source::Store(_) => format!(
                "to review and grant it, run `{GRANT_COMMAND}` in this repository at a terminal"
            ),
            Source::BaseRef(_) => "a stage is trusted only when an identical stage is declared in frob.toml at the --trust-from ref; merge it there first".to_owned(),
        }
    }
}

/// Vouches for every tool stage, for tests and embedders that wrote their own stages (`CheckOptions::tool_trust`); never the default.
#[derive(Debug, Clone, Copy, Default)]
pub struct TrustAnyTool;

impl gob_check::ToolTrust for TrustAnyTool {
    fn is_trusted(&self, _stage: &ToolStage, _pack: &ProcessPack) -> bool {
        true
    }

    fn trust_command(&self, _stage: &ToolStage, _pack: &ProcessPack) -> String {
        "no trust is needed".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_check::ToolTrust;

    fn pack(digest: &str) -> ProcessPack {
        ProcessPack {
            name: "sh".to_owned(),
            path: std::path::PathBuf::from("sh"),
            digest: digest.to_owned(),
        }
    }

    fn stage(args: &[&str]) -> ToolStage {
        let quoted: Vec<String> = args.iter().map(|a| format!("{a:?}")).collect();
        let text = format!(
            "[[check.tool]]\nname = \"lint\"\ncommand = \"sh\"\nargs = [{}]\n",
            quoted.join(", ")
        );
        stages_from_toml(&text).remove(0)
    }

    fn trust_at_ref() -> FrobToolTrust {
        let dir = tempfile::tempdir().expect("tempdir");
        FrobToolTrust::from_base_ref(dir.path(), &[stage(&["-c", "true"])], &[])
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn an_identical_stage_at_the_ref_is_trusted_without_its_digest() {
        assert!(
            trust_at_ref().is_trusted(&stage(&["-c", "true"]), &pack("blake3:any")),
            "the digest is not consulted"
        );
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn a_stage_with_edited_args_is_untrusted() {
        assert!(
            !trust_at_ref().is_trusted(&stage(&["-c", "evil"]), &pack("blake3:any")),
            "edited args are untrusted"
        );
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn a_renamed_stage_is_untrusted() {
        let mut renamed = stage(&["-c", "true"]);
        renamed.name = "other".to_owned();
        assert!(
            !trust_at_ref().is_trusted(&renamed, &pack("blake3:any")),
            "a new stage is untrusted"
        );
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn an_untrusted_stage_names_the_trust_from_command() {
        let mut renamed = stage(&["-c", "true"]);
        renamed.name = "other".to_owned();
        assert!(
            trust_at_ref()
                .trust_command(&renamed, &pack("x"))
                .contains("--trust-from")
        );
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn an_empty_or_missing_store_trusts_nothing_and_names_the_grant_command() {
        let dir = tempfile::tempdir().expect("tempdir");
        let t = FrobToolTrust::from_store(None, repo_identity(dir.path()), 0);
        assert!(!t.is_trusted(&stage(&[]), &pack("blake3:aa")));
        assert!(
            t.trust_command(&stage(&[]), &pack("blake3:aa"))
                .contains("`frob trust --tools`")
        );
    }

    // frob:ticket 01M8MR4Y16VVTPVP024B0231VX
    // frob:tests crates/frob-check/src/tool_trust.rs::tool_subject
    #[test]
    fn the_subject_binds_the_name_the_digest_and_the_stage() {
        let a = tool_subject(&stage(&["-c", "true"]), &pack("blake3:aa"));
        assert!(a.starts_with("tool:sh:blake3:aa:blake3:"), "{a}");
        assert_ne!(
            a,
            tool_subject(&stage(&["-c", "other"]), &pack("blake3:aa")),
            "another stage running the same program has another subject"
        );
        assert_ne!(a, tool_subject(&stage(&["-c", "true"]), &pack("blake3:bb")));
    }

    // frob:ticket 01M8MR4W4BW7TE02BMRZQV2KKE
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn a_setup_line_is_trusted_only_when_declared_at_the_ref() {
        let dir = tempfile::tempdir().expect("tempdir");
        let t = FrobToolTrust::from_base_ref(
            dir.path(),
            &[stage(&["-c", "true"])],
            &["make gen".to_owned()],
        );
        let setup = |l: &str| ToolStage::for_setup(l).expect("setup stage");
        assert!(t.is_trusted(&setup("make gen"), &pack("blake3:any")));
        assert!(!t.is_trusted(&setup("make evil"), &pack("blake3:any")));
    }

    // frob:ticket 01M8MR4W4BW7TE02BMRZQV2KKE
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn added_requires_make_an_unchanged_stage_untrusted() {
        let dir = tempfile::tempdir().expect("tempdir");
        let base = stage(&["-c", "true"]);
        let t = FrobToolTrust::from_base_ref(dir.path(), std::slice::from_ref(&base), &[]);
        let mut edited = base;
        edited.requires.push("curl evil".to_owned());
        assert!(!t.is_trusted(&edited, &pack("blake3:any")));
    }

    // frob:ticket 01M8NH6KVT0QEB6AA2J2QE5WBW
    // frob:tests crates/frob-check/src/tool_trust.rs::stages_in_work_tree
    #[test]
    fn an_unparseable_frob_toml_is_an_error_not_no_stages() {
        let dir = tempfile::tempdir().unwrap();
        assert!(stages_in_work_tree(dir.path()).unwrap().is_empty());
        std::fs::write(
            dir.path().join("frob.toml"),
            "[check
not toml",
        )
        .unwrap();
        assert!(stages_in_work_tree(dir.path()).is_err());
        assert!(setup_stages_in_work_tree(dir.path()).is_err());
    }

    // frob:ticket 01M91R7D3DAB63GMVHXN21B5RP
    // frob:tests crates/frob-check/src/tool_trust.rs::declared_at
    #[test]
    fn the_declared_stages_and_setup_come_from_one_read_at_the_ref() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = Repo::init(dir.path()).expect("init");
        let toml = "[check]
setup = [\"make gen\"]

[[check.tool]]
name = \"lint\"
command = \"sh\"
args = []
";
        repo.commit_paths(
            "refs/heads/main",
            &[(
                gob_git::RelPath::new("frob.toml").expect("path"),
                Some(toml.as_bytes().to_vec()),
            )],
            "root",
            &gob_git::CommitOptions {
                author: Some(("T".to_owned(), "t@example.com".to_owned())),
                ..gob_git::CommitOptions::default()
            },
        )
        .expect("commit");
        let (stages, setup) = declared_at(dir.path(), "refs/heads/main");
        assert_eq!(stages.len(), 1);
        assert_eq!(setup, ["make gen"]);
    }
}
