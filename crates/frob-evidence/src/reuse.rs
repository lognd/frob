//! Evidence reuse: a passing test run keyed by (tree digest, provider, ref, toolchain) is shared by every ticket at that head.
//!
//! The key's tree is the whole `HEAD^{tree}` of a clean work tree, the largest cone and so always sound; a narrower
//! cone (only the crates a run depends on) is a later refinement that changes the digest, not the shape.
//! Runs live in `<common git dir>/frob-evidence-runs/<key>.json`, shared by every worktree of the repository.

use std::path::PathBuf;
use std::time::Duration;

use gob_exec::Program;

use crate::provider::spec;
use crate::record::{EvidenceRecord, Provider, Status, digest_hex};
use crate::workspace::Workspace;

/// The directory under the repository's common git dir that holds the shared runs.
const RUNS_DIR: &str = "frob-evidence-runs";

// frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
/// True for the providers whose result is a deterministic function of the tree: the test runners.
pub fn reusable_provider(provider: Provider) -> bool {
    matches!(
        provider,
        Provider::Nextest
            | Provider::Pytest
            | Provider::Vitest
            | Provider::Jest
            | Provider::Dotnet
            | Provider::Unity
    )
}

// frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
/// The tree digest of `HEAD` when the work tree has no uncommitted tracked change, else `None` (a dirty tree is never keyed).
fn clean_tree(ws: &Workspace) -> Option<String> {
    let repo = ws.ledger.repo();
    let dirty = repo
        .status(&gob_git::StatusOptions {
            include_untracked: false,
        })
        .map_or(true, |s| !s.is_empty());
    if dirty {
        return None;
    }
    repo.rev_parse("HEAD^{tree}").ok().map(|t| t.to_string())
}

// frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
/// The toolchain identity of a provider's runs: `cargo -vV` (release and commit hash) for nextest, else the provider name alone.
fn toolchain(ws: &Workspace, provider: Provider) -> Option<String> {
    if provider != Provider::Nextest {
        return Some(provider.as_str().to_owned());
    }
    let probe = spec(
        Program::Cargo,
        vec!["-vV".to_owned()],
        &ws.root,
        Duration::from_secs(30),
    );
    let out = ws.runner().run(&probe).ok()?;
    (!out.stdout.trim().is_empty()).then(|| out.stdout.trim().to_owned())
}

// frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
/// The file that holds the run for this key, or `None` when the tree is dirty or the toolchain is unknown.
fn run_path(ws: &Workspace, provider: Provider, reference: &str) -> Option<PathBuf> {
    let tree = clean_tree(ws)?;
    let chain = toolchain(ws, provider)?;
    let key = digest_hex(format!("{tree}\n{}\n{reference}\n{chain}", provider.as_str()).as_bytes());
    Some(
        ws.ledger
            .repo()
            .common_dir()
            .join(RUNS_DIR)
            .join(format!("{key}.json")),
    )
}

// frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
/// The shared run for this key, re-stamped to the current head and offered for `accepts`; `None` when there is none or it no longer holds.
pub fn lookup(
    ws: &Workspace,
    provider: Provider,
    reference: &str,
    accepts: &[usize],
) -> Option<EvidenceRecord> {
    let path = run_path(ws, provider, reference)?;
    let text = std::fs::read_to_string(path).ok()?;
    let mut record: EvidenceRecord = serde_json::from_str(&text).ok()?;
    if !record.satisfies_close(&ws.store) || record.passed != Some(true) {
        return None;
    }
    record.accepts = accepts.to_vec();
    record.head = crate::guard::head_of(ws.ledger.repo());
    tracing::info!(reference, "reusing the shared evidence run at this tree");
    Some(record)
}

// frob:ticket 01MA66P27SS4Q1GWMRS9HBWCYH
/// Remember a passing measured `record` for later tickets at this tree; a failure to write is logged, never an error.
pub fn remember(ws: &Workspace, provider: Provider, reference: &str, record: &EvidenceRecord) {
    if record.passed != Some(true) || record.status != Status::Measured || record.dirty {
        return;
    }
    let Some(path) = run_path(ws, provider, reference) else {
        return;
    };
    let Ok(text) = serde_json::to_string(record) else {
        return;
    };
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(&path, text));
    if let Err(e) = written {
        tracing::warn!(error = %e, "could not remember the evidence run for reuse");
    }
}
