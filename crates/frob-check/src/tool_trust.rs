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

/// The trust-store subject of the tool program `pack`: its command name and binary digest.
///
/// A different binary under the same name is a different subject, so replacing the program drops trust.
#[must_use]
pub fn tool_subject(pack: &ProcessPack) -> String {
    format!("{TOOL_PREFIX}{}:{}", pack.name, pack.digest)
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
    let remote_url = Repo::discover(root)
        .ok()
        .and_then(|r| r.remote_url("origin"))
        .unwrap_or_default();
    RepoIdentity {
        root: gob_fs::canonical(root).unwrap_or_else(|_| root.to_path_buf()),
        root_commit: root_commit(root),
        remote_url,
    }
}

/// The `[[check.tool]]` stages declared in `frob.toml` at `base_ref`, read from git objects.
///
/// A missing file, an unreadable ref or an invalid file yields no stages, which trusts nothing.
#[must_use]
pub fn stages_at(root: &Path, base_ref: &str) -> Vec<ToolStage> {
    let Some(bytes) = Repo::discover(root)
        .ok()
        .and_then(|r| r.read_blob_at(base_ref, "frob.toml").ok().flatten())
    else {
        tracing::info!(
            base_ref,
            "no frob.toml at the base ref; no tool stage is trusted"
        );
        return Vec::new();
    };
    String::from_utf8(bytes)
        .ok()
        .map(|t| stages_from_toml(&t))
        .unwrap_or_default()
}

/// The `[[check.tool]]` stages in `frob.toml` text; invalid text yields none.
#[must_use]
pub fn stages_from_toml(text: &str) -> Vec<ToolStage> {
    gob_config::ConfigDocument::parse(text, Path::new("frob.toml"))
        .ok()
        .and_then(|d| CheckTable::from_document(&d).ok())
        .map(|t| t.tool)
        .unwrap_or_default()
}

/// The `[[check.tool]]` stages declared in the work tree's `frob.toml`.
#[must_use]
pub fn stages_in_work_tree(root: &Path) -> Vec<ToolStage> {
    CheckTable::load(root, crate::snapshot::PRODUCT)
        .map(|t| t.tool)
        .unwrap_or_default()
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

    /// Trust the stages in `declared` (those at the `--trust-from` ref); the user store is not read.
    #[must_use]
    pub fn from_base_ref(root: &Path, declared: &[ToolStage]) -> Self {
        Self {
            source: Source::BaseRef(declared.iter().map(ToolStage::resolved).collect()),
            identity: repo_identity(root),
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
                store.consult(&self.identity, &tool_subject(pack), self.now),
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

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn a_stage_is_trusted_only_when_an_identical_one_is_declared_at_the_ref() {
        let dir = tempfile::tempdir().expect("tempdir");
        let t = FrobToolTrust::from_base_ref(dir.path(), &[stage(&["-c", "true"])]);
        assert!(
            t.is_trusted(&stage(&["-c", "true"]), &pack("blake3:any")),
            "the digest is not consulted"
        );
        assert!(
            !t.is_trusted(&stage(&["-c", "evil"]), &pack("blake3:any")),
            "edited args are untrusted"
        );
        let mut renamed = stage(&["-c", "true"]);
        renamed.name = "other".to_owned();
        assert!(
            !t.is_trusted(&renamed, &pack("blake3:any")),
            "a new stage is untrusted"
        );
        assert!(
            t.trust_command(&renamed, &pack("x"))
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

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::tool_subject
    #[test]
    fn the_subject_binds_the_name_and_the_digest() {
        assert_eq!(tool_subject(&pack("blake3:aa")), "tool:sh:blake3:aa");
    }
}
