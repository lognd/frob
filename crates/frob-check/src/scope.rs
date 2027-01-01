//! `--ticket` scoping: the ticket's files plus dependents, and the diff-based rules.

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap};

use frob_lease::{Holder, Lease, LeaseConfig, LeaseStore, overlap::glob_set, scope001};
use frob_ledger::{Ledger, LedgerConfig, RefMode, TicketId};
use gob_git::{GitError, RelPath, Repo, TreeRef};
use gob_rules::{Finding, RuleDecl, RuleId, Severity};
use gob_symbols::{Admit, CallEdge, CallQualifier, SymbolGraph, SymbolRecord};
use gob_walk::PatternSet;

use gob_check::{BranchChanges, CheckError, ScopeView, Snapshot, public_surface_differs};

use crate::product::Frob;

/// A resolved `--ticket`: where its scope lies and the lease SCOPE001 compares against.
pub struct TicketScope {
    /// The ticket handle with `~`.
    pub handle: String,
    /// The live lease, or one synthesized from the ticket scope; `None` for a ticketless diff scope.
    pub lease: Option<Lease>,
    /// Walked files in scope plus `ticket_hops` hops of dependents.
    pub files: BTreeSet<String>,
    /// `[lease] shared_files`: paths every ticket may touch without a lease violation.
    pub shared_files: Vec<String>,
    /// What the branch changed since `base`; `None` when the diff could not be read.
    pub changes: Option<BranchChanges>,
    /// The compiled lease-scope and shared-file globs, built on first use by [`Self::edits_allowed`].
    edit_globs: OnceCell<EditGlobs>,
}

/// The lease-scope globs and the shared-file globs; a set that does not compile matches nothing.
type EditGlobs = (Option<PatternSet>, Option<PatternSet>);

impl ScopeView for TicketScope {
    fn label(&self) -> &str {
        &self.handle
    }

    fn files(&self) -> &BTreeSet<String> {
        &self.files
    }

    fn changes(&self) -> Option<&BranchChanges> {
        self.changes.as_ref()
    }

    // frob:ticket 01M3ZX81T4DCMKXZXNSR5QDX7H
    fn fix_allows(&self, path: &str) -> bool {
        self.edits_allowed(path)
    }

    fn widen_hint(&self, path: &str) -> Option<String> {
        self.lease
            .as_ref()
            .map(|_| format!("frob lease widen {} --glob {path}", self.handle))
    }
}

impl TicketScope {
    /// Whether `--fix` may edit `path`: it matches the lease globs or a shared file, or (a diff
    /// scope, which has no lease) it is one of the files the diff names; dependents never count.
    // frob:ticket 01M936KK8RKA3MP88GM4HTXCMT
    pub(crate) fn edits_allowed(&self, path: &str) -> bool {
        let Some(lease) = &self.lease else {
            // `files` holds the dependents too (and every file when the diff was unreadable), so only the diff itself counts.
            return self
                .changes
                .as_ref()
                .is_some_and(|c| c.files.contains(path));
        };
        let (scope, shared) = self.edit_globs.get_or_init(|| {
            (
                glob_set(&lease.scope).ok(),
                glob_set(&self.shared_files).ok(),
            )
        });
        let hit = |set: &Option<PatternSet>| set.as_ref().is_some_and(|s| s.is_match(path));
        hit(scope) || hit(shared)
    }
}

/// The branch's changed files against `base`, and which of them can alter a crate's public API.
///
/// A manifest, an added or removed Rust file, or a Rust file whose public surface differs from
/// the merge base counts as an API change; any read failure counts as one too, so the answer
/// only ever errs wide (frob:ticket 01M4MH62ATTYVEF66Y4C93BJQC).
#[allow(
    clippy::disallowed_methods,
    reason = "compares the working tree against the merge-base blob; the walk is not involved"
)]
fn branch_api_changes(
    repo: &Repo,
    root: &std::path::Path,
    base: &str,
    ledger: &LedgerConfig,
) -> Option<BranchChanges> {
    let paths = match branch_changes(repo, base, ledger) {
        Ok(p) => p,
        Err(err) => {
            tracing::warn!(%err, "branch diff unreadable; tool stages keep the full closure");
            return None;
        }
    };
    let from = match repo.merge_base(base, "HEAD") {
        Ok(Some(mb)) => mb.to_string(),
        _ => base.to_owned(),
    };
    let mut out = BranchChanges::default();
    for p in paths {
        let path = p.as_str().to_owned();
        let api = if path.ends_with("Cargo.toml") {
            true
        } else if std::path::Path::new(&path)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("rs"))
        {
            surface_changed(repo, root, &from, &path)
        } else {
            false
        };
        if api {
            out.api.insert(path.clone());
        }
        out.files.insert(path);
    }
    tracing::info!(
        files = out.files.len(),
        api = out.api.len(),
        "branch changes classified"
    );
    Some(out)
}

/// Whether the public surface of Rust file `path` differs from its merge-base blob; unreadable counts as changed.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn surface_changed(repo: &Repo, root: &std::path::Path, from: &str, path: &str) -> bool {
    match capped_blobs(repo, root, from, path) {
        Some((b, n)) => String::from_utf8(b).map_or(true, |b| public_surface_differs(&b, &n)),
        None => true,
    }
}

/// The merge-base blob and the working-tree text of `path`, `None` when either is missing or unreadable.
// frob:ticket 01MB6RH3F58HZZECPKMS30YMZY
fn capped_blobs(
    repo: &Repo,
    root: &std::path::Path,
    from: &str,
    path: &str,
) -> Option<(Vec<u8>, String)> {
    let before = repo.read_blob_at_capped(from, path, gob_fs::MAX_CONFIG_BYTES);
    let now = gob_fs::read_regular_capped(&root.join(path), gob_fs::MAX_CONFIG_BYTES);
    match (before, now) {
        (Ok(Some(b)), Ok(Some(n))) => Some((b, n)),
        _ => None,
    }
}

/// Files whose symbols call into a symbol of the keyed file, from the call edges.
///
/// Resolved and ambiguous (May) edges count as written. An unresolved edge (a call into another
/// crate, or one the resolver cannot place) counts against every function or method of the same
/// name the call's qualifier does not rule out, so the cone only ever errs wide
/// (frob:ticket 01M4GRV9YMN2VEPCTMMD5ZJPVH).
fn dependents(graph: &SymbolGraph) -> HashMap<String, BTreeSet<String>> {
    let mut map: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut add = |callee: &str, caller: &str| {
        if callee != caller {
            map.entry(callee.to_owned())
                .or_default()
                .insert(caller.to_owned());
        }
    };
    let mut by_name: HashMap<&str, Vec<&SymbolRecord>> = HashMap::new();
    for rec in graph.records() {
        if let Some(name) = rec.symref.name() {
            by_name.entry(name).or_default().push(rec);
        }
    }
    let mut seen: std::collections::HashSet<(&str, &str, Option<&CallQualifier>)> =
        std::collections::HashSet::new();
    for edge in graph.call_edges() {
        match edge {
            CallEdge::Resolved { caller, callee } => add(callee.path(), caller.path()),
            CallEdge::Ambiguous { caller, candidates } => {
                for c in candidates {
                    add(c.path(), caller.path());
                }
            }
            CallEdge::Unresolved {
                caller,
                name,
                qualifier,
            } => {
                // The same call (name and qualifier) from one file adds the same dependents each time.
                if !seen.insert((caller.path(), name.as_str(), qualifier.as_ref())) {
                    continue;
                }
                for rec in by_name.get(name.as_str()).into_iter().flatten() {
                    let possible = match qualifier {
                        Some(q) => graph.admits(q, rec) != Admit::No,
                        None => true,
                    };
                    if possible {
                        add(rec.symref.path(), caller.path());
                    }
                }
            }
        }
    }
    map
}

/// `files` plus `hops` hops of dependents, from the call-edge graph.
fn with_dependents(
    snap: &Snapshot<Frob>,
    mut files: BTreeSet<String>,
    hops: u32,
) -> BTreeSet<String> {
    let deps = dependents(&snap.inputs.ack.graph);
    let mut frontier = files.clone();
    for hop in 0..hops {
        let next: BTreeSet<String> = frontier
            .iter()
            .filter_map(|f| deps.get(f))
            .flatten()
            .filter(|f| !files.contains(*f))
            .cloned()
            .collect();
        tracing::debug!(hop, added = next.len(), "dependents added");
        if next.is_empty() {
            break;
        }
        files.extend(next.iter().cloned());
        frontier = next;
    }
    files
}

/// Reference `CheckOptions::diff_base` runs hand to the generic pipeline in place of a ticket.
pub(crate) const DIFF_SCOPE_REF: &str = "@diff-base";

/// Scope a run to what the tree changed since `base` (any ref or oid) plus `hops` of dependents,
/// with no ticket, lease or ledger involved.
pub(crate) fn resolve_diff(
    snap: &Snapshot<Frob>,
    hops: u32,
    base: &str,
    ledger: &LedgerConfig,
) -> Result<TicketScope, CheckError> {
    let repo = Repo::discover_shared(&snap.core.root)
        .map_err(|e| CheckError::Ticket(format!("diff base `{base}`: {e}")))?;
    repo.rev_parse(base)
        .map_err(|e| CheckError::Ticket(format!("diff base `{base}` does not resolve: {e}")))?;
    let changes = branch_api_changes(&repo, &snap.core.root, base, ledger);
    let seed: BTreeSet<String> = changes.as_ref().map_or_else(
        || snap.core.entries.iter().map(|e| e.path.clone()).collect(),
        |c| {
            snap.core
                .entries
                .iter()
                .filter(|e| c.files.contains(&e.path))
                .map(|e| e.path.clone())
                .collect()
        },
    );
    let files = with_dependents(snap, seed, hops);
    tracing::info!(base, files = files.len(), "diff-base file set computed");
    Ok(TicketScope {
        handle: format!("diff:{base}"),
        lease: None,
        files,
        shared_files: Vec::new(),
        changes,
        edit_globs: OnceCell::new(),
    })
}

/// Resolve `reference` against the ledger and compute the files of the scoped run.
pub(crate) fn resolve(
    snap: &Snapshot<Frob>,
    reference: &str,
    hops: u32,
    (explicit, default): (Option<&str>, &str),
    lease_cfg: LeaseConfig,
) -> Result<TicketScope, CheckError> {
    let shared_files = lease_cfg.shared_files.clone();
    let state = snap.inputs.ledger.as_ref().ok_or_else(|| {
        CheckError::NoLedger(
            "--ticket needs a git repository whose ledger holds tickets".to_owned(),
        )
    })?;
    let ledger = &state.ledger;
    let id = ledger
        .resolve(reference)
        .map_err(|e| CheckError::Ticket(format!("{reference}: {e}")))?;
    let view = ledger
        .show(id)
        .map_err(|e| CheckError::Ticket(format!("{reference}: {e}")))?;
    let handle = view.summary.handle.clone();
    let live = match LeaseStore::open(ledger.repo(), lease_cfg, ledger.clock().clone())
        .and_then(|s| s.live_lease(id))
    {
        Ok(l) => l,
        Err(err) => {
            tracing::warn!(%err, "lease lookup failed; using the ticket scope");
            None
        }
    };
    let (globs, lease) = if let Some(l) = live {
        tracing::info!(%handle, scope = ?l.scope, "scoping to the lease");
        (l.scope.clone(), l)
    } else {
        {
            let globs = view.ticket.front.scope.clone();
            tracing::info!(%handle, scope = ?globs, "no live lease; scoping to the ticket scope");
            let now = ledger.clock().now().seconds();
            let lease = Lease {
                ticket: id,
                holder: Holder {
                    actor: String::new(),
                    worktree: snap.core.root.clone(),
                },
                scope: globs.clone(),
                acquired_at: now,
                renewed_at: now,
                ttl_secs: 0,
                history: Vec::new(),
                queued: false,
                agent: None,
                touched_at: None,
                touch_note: None,
                base: None,
            };
            (globs, lease)
        }
    };
    let set = glob_set(&globs).map_err(|e| CheckError::Ticket(format!("{handle}: {e}")))?;
    let files: BTreeSet<String> = snap
        .core
        .entries
        .iter()
        .filter(|e| set.is_match(e.path.as_str()))
        .map(|e| e.path.clone())
        .collect();
    let files = with_dependents(snap, files, hops);
    tracing::info!(%handle, files = files.len(), "ticket file set computed");
    let base = effective_base(explicit, &lease, default);
    let changes = branch_api_changes(ledger.repo(), &snap.core.root, &base, ledger.config());
    Ok(TicketScope {
        handle,
        lease: Some(lease),
        files,
        shared_files,
        changes,
        edit_globs: OnceCell::new(),
    })
}

/// The diff base of a `--ticket` run: the explicit `--base`, else the commit `work --here` pinned on the lease, else `[check] base` (frob:ticket 01M4CTV0F8HWA7DPXYYDBE4TDJ).
pub(crate) fn effective_base(explicit: Option<&str>, lease: &Lease, default: &str) -> String {
    let base = explicit.or(lease.base.as_deref()).unwrap_or(default);
    tracing::debug!(base, "ticket diff base chosen");
    base.to_owned()
}

/// The validated id of the declared rule `R`.
fn id_of<R: RuleDecl>() -> RuleId {
    R::DEF
        .id
        .parse()
        .unwrap_or_else(|e| unreachable!("the rule attribute validates the id: {e}"))
}

fn unresolved(rule: RuleId, message: String) -> Finding {
    Finding::new(rule, Severity::Unresolved, None, message, "base")
}

/// Root lock files written by frob's own verbs; SCOPE001 never counts them as branch changes.
const BOOKKEEPING_LOCKS: [&str; 2] = ["frob.lock", "grimble.lock"];

/// Paths this branch changed since it left `base`, committed or not, minus ledger bookkeeping.
///
/// Diffs the worktree against `merge_base(base, HEAD)` (three-dot semantics) so
/// commits that only landed on `base` never count. Everything under the ledger
/// directory is written by frob's own ledger commits, so it is exempt; so are
/// the root lock files (`frob.lock` by `frob ack`, `grimble.lock`), whose
/// content stays under the drift rules.
pub(crate) fn branch_changes(
    repo: &Repo,
    base: &str,
    ledger: &LedgerConfig,
) -> Result<Vec<RelPath>, GitError> {
    let from = if let Some(mb) = repo.merge_base(base, "HEAD")? {
        tracing::debug!(base, merge_base = %mb, "SCOPE001 diffs from the merge base");
        TreeRef::Oid(mb)
    } else {
        tracing::warn!(
            base,
            "no merge base with HEAD; diffing against the base tip"
        );
        TreeRef::Ref(base.to_owned())
    };
    let paths = repo
        .diff_names(&from, &TreeRef::WorkTree)?
        .into_iter()
        .filter(|c| {
            let ledger = ledger.is_ledger_path(&c.path);
            if ledger {
                tracing::trace!(path = %c.path, "ledger path exempt from SCOPE001");
            }
            let lock = BOOKKEEPING_LOCKS.contains(&c.path.as_str());
            if lock {
                tracing::trace!(path = %c.path, "lock file exempt from SCOPE001");
            }
            !ledger && !lock
        })
        .filter_map(|c| RelPath::new(c.path).ok())
        .collect();
    Ok(paths)
}

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// A fragment's blob on the default base and its file in the work tree, each as read.
type FragmentSides = (
    Result<Option<Vec<u8>>, gob_git::GitError>,
    std::io::Result<Option<String>>,
);

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// Both readings of fragment `p`: its blob on `fallback` and the file in the work tree.
fn fragment_sides(
    repo: &Repo,
    root: &std::path::Path,
    fallback: &str,
    p: &RelPath,
) -> FragmentSides {
    (
        repo.read_blob_at_capped(fallback, p.as_str(), gob_fs::MAX_CONFIG_BYTES),
        gob_fs::read_regular_capped(&root.join(p.as_str()), gob_fs::MAX_CONFIG_BYTES),
    )
}

// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
/// Whether the two readings are present and byte-identical; an unreadable side is not merged.
fn fragment_is_merged(sides: &FragmentSides) -> bool {
    matches!(sides, (Ok(Some(a)), Ok(Some(b))) if a == b.as_bytes())
}

/// `paths` minus other tickets' changelog fragments already on the default base, byte for byte.
///
/// A branch that took in `fallback` while its lease base stayed older sees every merged ticket's
/// fragment in its diff; those are not this branch's changes. A fragment the branch added or
/// edited differs from `fallback` (or is absent there) and is kept. An unreadable side keeps it.
// frob:ticket 01M9PY6V1PVBJGRXYT77NVX50C
// frob:ticket 01MB79KA3WANBYJYTD2G6TADQ0
fn without_merged_fragments(
    repo: &Repo,
    root: &std::path::Path,
    fallback: &str,
    paths: Vec<RelPath>,
) -> Vec<RelPath> {
    paths
        .into_iter()
        .filter(|p| {
            if !p.as_str().starts_with("changelog.d/") {
                return true;
            }
            let merged = fragment_is_merged(&fragment_sides(repo, root, fallback, p));
            if merged {
                tracing::debug!(path = %p, fallback, "fragment already on the default base; not a branch change");
            }
            !merged
        })
        .collect()
}

// frob:ticket 01M4FEMT44H1WREASQ7EK8T90W
/// The `ids` still to check against the base: under `ref_mode = branch` the ledger lives on the
/// checked-out branch, so ids already present on that branch are resolved and dropped here.
///
/// In trunk mode, or when the branch ref or a read cannot be resolved, `ids` is returned whole.
fn missing_on_branch_ledger<'a>(ids: &[&'a str], ledger: &Ledger) -> Vec<&'a str> {
    if ledger.config().mode == RefMode::Trunk {
        return ids.to_vec();
    }
    let branch_ref = match ledger.ledger_ref() {
        Ok(r) => r,
        Err(err) => {
            tracing::warn!(%err, "branch ledger ref unresolved; TICK002 reads the base only");
            return ids.to_vec();
        }
    };
    ids.iter()
        .copied()
        .filter(|raw| {
            let on_branch = raw.parse::<TicketId>().is_ok()
                && ledger.ticket_exists_at(&branch_ref, raw).unwrap_or(false);
            if on_branch {
                tracing::debug!(
                    ticket = raw,
                    branch_ref,
                    "TICK002: ticket resolved on the branch ledger"
                );
            }
            !on_branch
        })
        .collect()
}

// frob:ticket 01M4FDQ3841JN891PHV248NC9A
/// The `ids` not present at the `fallback` base: a stacked branch's lease-start commit predates
/// tickets committed on the default base, so those are not judged against the lease base.
fn unknown_on_fallback<'a>(ids: &[&'a str], fallback: &str, ledger: &Ledger) -> Vec<&'a str> {
    ids.iter()
        .copied()
        .filter(|raw| {
            let known = raw.parse::<TicketId>().is_ok()
                && ledger.ticket_exists_at(fallback, raw).unwrap_or(false);
            if known {
                tracing::debug!(
                    ticket = raw,
                    fallback,
                    "TICK002: ticket resolved on the default base"
                );
            }
            !known
        })
        .collect()
}

// frob:ticket 01M413V8CDKKBSBV8JDV92VDGB
// frob:ticket 01M4FDQ3841JN891PHV248NC9A
// frob:ticket 01M9PY6V1PVBJGRXYT77NVX50C
/// `SCOPE001` (diff against `base` versus the lease) and `TICK002` (referenced tickets on `base`).
///
/// `base` is the effective base (explicit, else the lease-start commit, else `fallback`). When it
/// does not resolve (rebased or collected away) the `fallback` base is used instead; tickets that
/// are absent at a lease-start `base` but present at `fallback` are not reported by `TICK002`.
///
/// `diff` receives the paths of the branch diff (the set SCOPE001 judged) when it could be computed.
pub(crate) fn ticket_rules(
    snap: &Snapshot<Frob>,
    scope: &TicketScope,
    base: &str,
    fallback: &str,
    diff: &mut Option<BTreeSet<String>>,
) -> Vec<Finding> {
    let shared = &scope.shared_files;
    let Some(lease) = &scope.lease else {
        return Vec::new();
    };
    let Some(state) = &snap.inputs.ledger else {
        return Vec::new();
    };
    let repo = match Repo::discover_shared(&snap.core.root) {
        Ok(r) => r,
        Err(err) => {
            let msg = format!("repository unreadable ({err}); SCOPE001 and TICK002 not evaluated");
            return vec![
                unresolved(id_of::<frob_lease::Scope001>(), msg.clone()),
                unresolved(id_of::<frob_ledger::rules::tick002::Tick002>(), msg),
            ];
        }
    };
    let base = if base != fallback && repo.rev_parse(base).is_err() {
        tracing::warn!(
            base,
            fallback,
            "lease base does not resolve; using the default base"
        );
        fallback
    } else {
        base
    };
    if let Err(err) = repo.rev_parse(base) {
        tracing::warn!(base, %err, "base ref does not resolve");
        let msg = format!("base ref `{base}` does not resolve ({err}); set --base or [check] base");
        return vec![
            unresolved(
                id_of::<frob_lease::Scope001>(),
                format!("{msg}; SCOPE001 not evaluated"),
            ),
            unresolved(
                id_of::<frob_ledger::rules::tick002::Tick002>(),
                format!("{msg}; TICK002 not evaluated"),
            ),
        ];
    }
    let mut out = Vec::new();
    match branch_changes(&repo, base, state.ledger.config()) {
        Ok(paths) => {
            let paths = without_merged_fragments(&repo, &snap.core.root, fallback, paths);
            out.extend(scope001(&paths, lease, shared));
            tracing::debug!(paths = paths.len(), "ticket diff set recorded");
            *diff = Some(paths.iter().map(|p| p.as_str().to_owned()).collect());
        }
        Err(err) => out.push(unresolved(
            id_of::<frob_lease::Scope001>(),
            format!("diff against `{base}` failed ({err}); SCOPE001 not evaluated"),
        )),
    }
    let mut ids: BTreeSet<&str> = BTreeSet::new();
    for d in snap
        .inputs
        .directives
        .iter()
        .filter(|d| d.namespace == "frob" && d.verb == "ticket")
    {
        let in_scope = snap
            .inputs
            .ack
            .files
            .path(d.span.file)
            .is_some_and(|p| scope.files.contains(p));
        if let (true, Some(tok)) = (in_scope, d.args.positional.first()) {
            ids.insert(tok.value.as_str());
        }
    }
    let ids: Vec<&str> = ids.into_iter().collect();
    let ids = missing_on_branch_ledger(&ids, &state.ledger);
    let ids = if base == fallback {
        ids
    } else {
        unknown_on_fallback(&ids, fallback, &state.ledger)
    };
    match frob_ledger::tick::tick002(&ids, base, &state.ledger) {
        Ok(f) => out.extend(f),
        Err(err) => out.push(unresolved(
            id_of::<frob_ledger::rules::tick002::Tick002>(),
            format!("TICK002 could not read `{base}` ({err})"),
        )),
    }
    out
}

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "a test reads the git config it just initialised"
)]
mod tests {
    // frob:tests crates/frob-check/src/scope.rs::effective_base
    #[test]
    fn ticket_diff_base_prefers_explicit_then_pinned_then_default() {
        let now: gob_time::Stamp = "2026-10-02T14:03:11Z".parse().expect("stamp");
        let mut lease = Lease {
            ticket: TicketId::mint(),
            holder: Holder {
                actor: String::new(),
                worktree: std::path::PathBuf::new(),
            },
            scope: Vec::new(),
            acquired_at: now,
            renewed_at: now,
            ttl_secs: 0,
            history: Vec::new(),
            queued: false,
            agent: None,
            touched_at: None,
            touch_note: None,
            base: None,
        };
        assert_eq!(effective_base(None, &lease, "main"), "main");
        lease.base = Some("abc123".to_owned());
        assert_eq!(effective_base(None, &lease, "main"), "abc123");
        assert_eq!(effective_base(Some("dev"), &lease, "main"), "dev");
    }

    // frob:tests crates/frob-check/src/scope.rs::TicketScope.edits_allowed
    #[test]
    fn fix_edits_stop_at_the_lease_and_hint_the_widen_command() {
        use gob_check::ScopeView;
        let now: gob_time::Stamp = "2026-10-02T14:03:11Z".parse().expect("stamp");
        let lease = Lease {
            ticket: TicketId::mint(),
            holder: Holder {
                actor: String::new(),
                worktree: std::path::PathBuf::new(),
            },
            scope: vec!["src/in/**".to_owned()],
            acquired_at: now,
            renewed_at: now,
            ttl_secs: 0,
            history: Vec::new(),
            queued: false,
            agent: None,
            touched_at: None,
            touch_note: None,
            base: None,
        };
        let scope = TicketScope {
            handle: "~T".to_owned(),
            lease: Some(lease),
            files: BTreeSet::from(["src/dep.rs".to_owned()]),
            shared_files: vec!["Cargo.lock".to_owned()],
            changes: None,
            edit_globs: OnceCell::new(),
        };
        assert!(scope.fix_allows("src/in/a.rs"));
        assert!(scope.fix_allows("Cargo.lock"));
        assert!(
            !scope.fix_allows("src/dep.rs"),
            "dependents are not editable"
        );
        assert!(!scope.fix_allows("src/out.rs"));
        assert_eq!(
            scope.widen_hint("src/out.rs").as_deref(),
            Some("frob lease widen ~T --glob src/out.rs")
        );
    }

    use super::*;

    // frob:ticket 01M936KK8RKA3MP88GM4HTXCMT
    // frob:tests crates/frob-check/src/scope.rs::TicketScope.edits_allowed
    #[test]
    fn a_diff_scope_fix_edits_only_the_files_the_diff_names() {
        use gob_check::ScopeView;
        let mut changes = BranchChanges::default();
        changes.files.insert("src/a.rs".to_owned());
        let scope = TicketScope {
            handle: "diff:main".to_owned(),
            lease: None,
            files: BTreeSet::from(["src/a.rs".to_owned(), "src/dep.rs".to_owned()]),
            shared_files: Vec::new(),
            changes: Some(changes),
            edit_globs: OnceCell::new(),
        };
        assert!(scope.fix_allows("src/a.rs"));
        assert!(
            !scope.fix_allows("src/dep.rs"),
            "dependents are not editable"
        );
    }

    // frob:ticket 01M936KK8RKA3MP88GM4HTXCMT
    // frob:tests crates/frob-check/src/scope.rs::TicketScope.edits_allowed
    #[test]
    fn a_diff_scope_with_an_unreadable_diff_allows_no_fix_edit() {
        use gob_check::ScopeView;
        let scope = TicketScope {
            handle: "diff:main".to_owned(),
            lease: None,
            files: BTreeSet::from(["src/a.rs".to_owned()]),
            shared_files: Vec::new(),
            changes: None,
            edit_globs: OnceCell::new(),
        };
        assert!(!scope.fix_allows("src/a.rs"));
    }
    use frob_ledger::model::TicketType;
    use frob_ledger::ops::NewTicket;
    use gob_git::CommitOptions;

    // frob:ticket 01M4FEMT44H1WREASQ7EK8T90W
    // frob:tests crates/frob-check/src/scope.rs::missing_on_branch_ledger
    #[test]
    fn a_ticket_created_on_the_branch_resolves_in_branch_mode_only() {
        for (mode, resolved) in [
            (RefMode::Branch, true),
            (RefMode::Orphan, true),
            (RefMode::Trunk, false),
        ] {
            let dir = tempfile::tempdir().expect("tempdir");
            let repo = Repo::init(dir.path()).expect("init");
            let git_dir = repo.git_dir().to_path_buf();
            std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/main\n").expect("head");
            let cfg = std::fs::read_to_string(git_dir.join("config")).expect("config");
            std::fs::write(
                git_dir.join("config"),
                format!("{cfg}[user]\n\tname = T\n\temail = t@example.com\n"),
            )
            .expect("identity");
            drop(repo);
            let repo = Repo::discover(dir.path()).expect("discover");
            repo.commit_paths(
                "refs/heads/main",
                &[(
                    RelPath::new("README.md").expect("path"),
                    Some(b"x\n".to_vec()),
                )],
                "root",
                &CommitOptions::default(),
            )
            .expect("root");
            std::fs::write(
                git_dir.join("refs/heads/topic"),
                format!("{}\n", repo.rev_parse("refs/heads/main").expect("main")),
            )
            .expect("topic");
            std::fs::write(git_dir.join("HEAD"), "ref: refs/heads/topic\n").expect("head");
            let repo = Repo::discover(dir.path()).expect("discover");
            let cfg = LedgerConfig {
                mode,
                ..LedgerConfig::default()
            };
            if mode == RefMode::Orphan {
                frob_ledger::branch::init_branch(&repo, &cfg.branch, cfg.cas_retries)
                    .expect("ticket branch");
            }
            let ledger = Ledger::open(repo, cfg, std::sync::Arc::new(gob_time::SystemClock));
            let id = ledger
                .new_ticket(NewTicket::new("On topic", TicketType::Task))
                .expect("new")
                .ticket
                .front
                .id
                .to_string();
            let ghost = TicketId::mint().to_string();
            let left = missing_on_branch_ledger(&[&id, &ghost], &ledger);
            if resolved {
                assert_eq!(left, vec![ghost.as_str()]);
            } else {
                assert_eq!(left.len(), 2);
            }
        }
    }

    /// A repository whose `main` holds `blob` as `a.rs`, with the working file at `dir/a.rs` left to the caller.
    fn repo_with_blob(dir: &std::path::Path, blob: Vec<u8>) -> Repo {
        init_repo_with_identity(dir);
        let repo = Repo::discover(dir).expect("discover");
        commit_blob(&repo, blob);
        repo
    }

    /// Initialise a repository at `dir` and give it a committer identity.
    fn init_repo_with_identity(dir: &std::path::Path) {
        let repo = Repo::init(dir).expect("init");
        let git_dir = repo.git_dir().to_path_buf();
        let cfg = std::fs::read_to_string(git_dir.join("config")).expect("config");
        std::fs::write(
            git_dir.join("config"),
            format!(
                "{cfg}[user]
	name = T
	email = t@example.com
"
            ),
        )
        .expect("identity");
    }

    /// Commit `blob` as `a.rs` onto `main`.
    fn commit_blob(repo: &Repo, blob: Vec<u8>) {
        repo.commit_paths(
            "refs/heads/main",
            &[(RelPath::new("a.rs").expect("path"), Some(blob))],
            "root",
            &CommitOptions::default(),
        )
        .expect("root");
    }

    // frob:tests crates/frob-check/src/scope.rs::surface_changed
    /// A working file over `MAX_CONFIG_BYTES` is unreadable and so counts as changed; a small identical one does not.
    #[test]
    fn an_oversized_working_file_counts_as_changed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let repo = repo_with_blob(
            dir.path(),
            b"pub fn f() {}
"
            .to_vec(),
        );
        let file = dir.path().join("a.rs");
        std::fs::write(
            &file,
            b"pub fn f() {}
",
        )
        .expect("small");
        assert!(!surface_changed(
            &repo,
            dir.path(),
            "refs/heads/main",
            "a.rs"
        ));
        let big = std::fs::File::create(&file).expect("create");
        big.set_len(gob_fs::MAX_CONFIG_BYTES + 1).expect("grow");
        drop(big);
        assert!(surface_changed(
            &repo,
            dir.path(),
            "refs/heads/main",
            "a.rs"
        ));
    }

    // frob:tests crates/frob-check/src/scope.rs::surface_changed
    /// A merge-base blob over `MAX_CONFIG_BYTES` is refused unread and counts as changed.
    #[test]
    fn an_oversized_base_blob_counts_as_changed() {
        let dir = tempfile::tempdir().expect("tempdir");
        let len = usize::try_from(gob_fs::MAX_CONFIG_BYTES).expect("cap") + 1;
        let repo = repo_with_blob(dir.path(), vec![b' '; len]);
        std::fs::write(
            dir.path().join("a.rs"),
            b"pub fn f() {}
",
        )
        .expect("small");
        assert!(surface_changed(
            &repo,
            dir.path(),
            "refs/heads/main",
            "a.rs"
        ));
    }
}
