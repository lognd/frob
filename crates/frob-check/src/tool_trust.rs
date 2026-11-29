//! Trust for `[[check.tool]]` programs (docs/design/shared/security.md section 2.4, I11).
//!
//! `frob.toml` is repository content, so a stage it declares is unreviewed input. A stage runs only
//! when the binary it resolves to is trusted for this repository: granted in the user's trust store,
//! or, under `--trust-from REF`, recorded in the lock at `REF` (read from git objects, never from the
//! work tree; the user store is not consulted then). Everything else is Unresolved `untrusted` and
//! does not run.

// frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S

use std::path::Path;

use gob_exec::ProcessPack;
use gob_git::Repo;
use gob_trust::baseref::BaseRefTrust;
use gob_trust::{MachineKey, RepoIdentity, TrustStore, Verdict, resolve_key_path};

/// Prefix of the lock name and store subject that mark a tool program, so a tool never shadows a pack.
const TOOL_PREFIX: &str = "tool:";

/// The trust-store subject of the tool program `pack`: its command name and binary digest.
///
/// A different binary under the same name is a different subject, so replacing the program drops trust.
#[must_use]
pub fn tool_subject(pack: &ProcessPack) -> String {
    format!("{TOOL_PREFIX}{}:{}", pack.name, pack.digest)
}

/// The pack-lock name a tool program is recorded under (`tool:<command>`), its digest being the `tree`.
#[must_use]
pub fn tool_lock_name(pack: &ProcessPack) -> String {
    format!("{TOOL_PREFIX}{}", pack.name)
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

/// Where tool programs are trusted from for one run.
#[derive(Debug)]
enum Source {
    /// The user's trust store; `None` when the machine has no key or store, which trusts nothing.
    Store(Option<TrustStore>),
    /// The lock at the `--trust-from` ref.
    BaseRef(BaseRefTrust),
}

/// Decides whether a resolved `[[check.tool]]` program may run for this repository.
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
        Self {
            source: Source::Store(store),
            identity: repo_identity(root),
            now,
        }
    }

    /// Trust from `lock` read at the `--trust-from` ref; the user store is not read.
    #[must_use]
    pub fn from_base_ref(root: &Path, lock: BaseRefTrust) -> Self {
        Self {
            source: Source::BaseRef(lock),
            identity: repo_identity(root),
            now: 0,
        }
    }
}

impl gob_check::ToolTrust for FrobToolTrust {
    fn is_trusted(&self, pack: &ProcessPack) -> bool {
        match &self.source {
            Source::Store(Some(store)) => matches!(
                store.consult(&self.identity, &tool_subject(pack), self.now),
                Verdict::Trusted(_)
            ),
            Source::Store(None) => false,
            Source::BaseRef(lock) => lock
                .decide(&tool_lock_name(pack), &pack.digest)
                .is_trusted(),
        }
    }

    fn trust_command(&self, pack: &ProcessPack) -> String {
        match &self.source {
            Source::Store(_) => "frob trust".to_owned(),
            Source::BaseRef(_) => format!(
                "add [[pack]] name = \"{}\" tree = \"{}\" to the lock on the protected base ref, then re-run with --trust-from",
                tool_lock_name(pack),
                pack.digest
            ),
        }
    }
}

/// Vouches for every tool program, for tests and embedders that wrote their own stages (`CheckOptions::tool_trust`); never the default.
#[derive(Debug, Clone, Copy, Default)]
pub struct TrustAnyTool;

impl gob_check::ToolTrust for TrustAnyTool {
    fn is_trusted(&self, _pack: &ProcessPack) -> bool {
        true
    }

    fn trust_command(&self, _pack: &ProcessPack) -> String {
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

    fn base(lock: &str) -> FrobToolTrust {
        let dir = tempfile::tempdir().expect("tempdir");
        FrobToolTrust {
            source: Source::BaseRef(BaseRefTrust::from_lock_toml(lock).expect("lock")),
            identity: repo_identity(dir.path()),
            now: 0,
        }
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn a_tool_is_trusted_only_at_the_digest_the_base_lock_records() {
        let t = base(
            "lock_version = 1\ndigest_scheme = 1\n[[pack]]\nname = \"tool:sh\"\nversion = \"0\"\ntree = \"blake3:aa\"\n",
        );
        assert!(t.is_trusted(&pack("blake3:aa")));
        assert!(
            !t.is_trusted(&pack("blake3:bb")),
            "a changed binary is untrusted"
        );
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::FrobToolTrust
    #[test]
    fn an_empty_or_missing_store_trusts_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let t = FrobToolTrust {
            source: Source::Store(None),
            identity: repo_identity(dir.path()),
            now: 0,
        };
        assert!(!t.is_trusted(&pack("blake3:aa")));
        assert_eq!(t.trust_command(&pack("blake3:aa")), "frob trust");
    }

    // frob:ticket 01M8M95B0EWH1C2EHWYJVDGC9S
    // frob:tests crates/frob-check/src/tool_trust.rs::tool_subject
    #[test]
    fn the_subject_binds_the_name_and_the_digest() {
        assert_eq!(tool_subject(&pack("blake3:aa")), "tool:sh:blake3:aa");
    }
}
