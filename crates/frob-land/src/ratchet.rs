//! The land ratchet: land refuses only findings the ticket introduces (docs/design/shared/rules.md section 6, ~QAFRXM3).
//!
//! The base side is the same check run without a ticket scope on the base tip,
//! in a persistent detached checkout (`<git common dir>/frob/land-checkout`, moved to each base tip under a lock, its `target/` a dedicated warm directory, `frob/land-checkout-target`, apart from the ticket worktrees, which each own a real `target/`). Its finding
//! fingerprints are cached per code tree (the base tree without the ledger directory), engine version and
//! config digest in `<git common dir>/frob/land-base/<tree>-<key>.json`, shared by every worktree, so a second land on
//! the same code (from any ticket, a ledger-only base commit, or a `--wait` retry that did not move it) costs
//! one tool-free exact-commit pass; a base with changed code, a new engine or a changed config has a new key and so is recomputed (~F4YA3S9).
//! Findings are compared as multisets: a second occurrence of a fingerprint the base has once is new.
//! The base checkout's check opens the repository-shared cache (gob-cache), so every file
//! unchanged since an earlier check is a cache hit (~TSK0M4Y).

use gob_path::Shown;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use frob_check::CheckOptions;
use frob_check::CheckReport;
use frob_ledger::LedgerConfig;
use gob_git::Repo;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::LandError;
use crate::git::git;

/// Directory under `<common>/frob/` holding the per-base finding sets.
pub const LAND_BASE_DIR: &str = "land-base";

/// One finding as land's report lists it (pre-existing or resolved).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FindingNote {
    /// Finding fingerprint (lowercase hex, namespaced for a sibling finding).
    pub fingerprint: String,
    /// Rule id.
    pub rule: String,
    /// File the finding is in, when it has a location.
    pub path: Option<String>,
    /// Finding message.
    pub message: String,
}

/// The baseline land applied to the head findings: the base tip's, plus the tables the ticket branch adopted.
// frob:ticket 01M9W2VQGYSXW94JAV0CKHG3S2
// frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BaselineUse {
    /// The ref the base tip's baseline was read from.
    pub from: String,
    /// Keys the base tip's baseline lists, over every rule.
    pub keys: usize,
    /// Head findings the applied keys (base and adopted) muted.
    pub muted: usize,
    /// Rules whose table the ticket branch adopted (absent at the base tip) and land honoured.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub adopted: Vec<String>,
    /// Keys those adopted tables list.
    #[serde(default)]
    pub adopted_keys: usize,
}

impl BaselineUse {
    /// One sentence naming the keys applied, the branch-adopted tables among them and what they muted.
    // frob:ticket 01MA0G54B06MTF25BDSBQRPKYH
    pub fn describe(&self) -> String {
        use std::fmt::Write as _;
        let mut line = format!(
            "applied the {} key(s) of frob-baseline.toml on {}",
            self.keys, self.from
        );
        if !self.adopted.is_empty() {
            write!(
                line,
                " and the {} key(s) of the table(s) {} adopted on this ticket branch",
                self.adopted_keys,
                self.adopted.join(", ")
            )
            .ok();
        }
        write!(line, ", muting {} head finding(s)", self.muted).ok();
        line
    }
}

/// The finding fingerprints of one commit, as cached.
#[derive(Debug, Serialize, Deserialize)]
struct BaseSet {
    /// Digest of the base tree without the ledger directory the set belongs to.
    oid: String,
    /// Cache key (engine version and config digest) the set was computed under.
    key: String,
    /// Every finding of the unscoped check at that commit.
    findings: Vec<FindingNote>,
}

/// What the ratchet found beside the refusal: pre-existing blocking findings and resolved ones.
#[derive(Debug, Clone, Default)]
pub(crate) struct Ratchet {
    /// Blocking head findings already on the base tip.
    pub pre_existing: Vec<FindingNote>,
    /// Base findings the ticket fixed.
    pub resolved: Vec<FindingNote>,
    /// The ticket's affected cone at the checked tree (scope files plus dependents); `None` when the check did not report one.
    pub cone: Option<BTreeSet<String>>,
    // frob:ticket 01M4W7DAHAVC5HDWJJ5NPGXR8M
    /// Wall time of the check's stages (scoped run and its tool stages, head run, base findings).
    pub stages: Vec<crate::plan::StageTiming>,
    // frob:ticket 01M66G70CZQMQ6Y55Y5QJPFKV3
    /// Prune evidence from the full head run, for the baseline prune on the merge tree.
    pub prune: Option<gob_rules::PruneInput>,
    /// The base tip's baseline applied to the head findings, when the base has one.
    pub baseline: Option<BaselineUse>,
    // frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
    /// New blocking findings located outside the ticket's diff cone: reported, left to the merge train and CI.
    pub deferred: Vec<FindingNote>,
}

/// True when a change to `path` can move findings anywhere in the repository: a root-level
/// file, a model or a config or lock file (`.grmb`, `.toml`, `.lock`).
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
fn repo_wide_input(path: &str) -> bool {
    !path.contains('/')
        || Path::new(path).extension().is_some_and(|e| {
            ["grmb", "toml", "lock"]
                .iter()
                .any(|x| e.eq_ignore_ascii_case(x))
        })
}

/// True when the diff of a ticket can be judged within `cone`: a changed non-ledger path is
/// in the cone or a changelog fragment, and is neither deleted nor a repository-wide input.
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
fn change_is_scoped(
    c: &gob_git::ChangedPath,
    cone: &BTreeSet<String>,
    ledger: &LedgerConfig,
) -> bool {
    if ledger.is_ledger_path(&c.path) {
        return true;
    }
    c.kind != gob_git::ChangeKind::Deleted
        && !repo_wide_input(&c.path)
        && (cone.contains(&c.path) || c.path.starts_with("changelog.d/"))
}

/// The paths land judges new findings in: the ticket's cone plus the changelog fragments of its
/// diff; `None` (judge every finding) when there is no cone or the diff reaches past it.
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
pub(crate) fn judged_paths(
    changes: &[gob_git::ChangedPath],
    cone: Option<&BTreeSet<String>>,
    ledger: &LedgerConfig,
) -> Option<BTreeSet<String>> {
    let cone = cone?;
    if let Some(c) = changes.iter().find(|c| !change_is_scoped(c, cone, ledger)) {
        tracing::info!(path = %c.path, "ticket diff reaches past its cone; every finding is judged");
        return None;
    }
    let mut judged = cone.clone();
    judged.extend(
        changes
            .iter()
            .filter(|c| !ledger.is_ledger_path(&c.path))
            .map(|c| c.path.clone()),
    );
    Some(judged)
}

/// Split `new` into the findings land refuses and those it defers: a finding is deferred only
/// when it is located in a non-ledger file outside `judged` that is no repository-wide input.
/// Unlocated, ledger and model findings are always judged; `None` judges everything (fail closed).
// frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
pub(crate) fn split_out_of_scope(
    new: Vec<FindingNote>,
    judged: Option<&BTreeSet<String>>,
    ledger: &LedgerConfig,
) -> (Vec<FindingNote>, Vec<FindingNote>) {
    let Some(judged) = judged else {
        return (new, Vec::new());
    };
    new.into_iter().partition(|n| {
        n.path
            .as_deref()
            .is_none_or(|p| judged.contains(p) || ledger.is_ledger_path(p) || repo_wide_input(p))
    })
}

/// The notes of every finding in `report`, with fingerprints as the report prints them.
pub(crate) fn notes(report: &CheckReport) -> Vec<FindingNote> {
    report
        .findings
        .iter()
        .map(|f| FindingNote {
            fingerprint: report.fingerprint_of(f),
            rule: f.rule.to_string(),
            path: f
                .span
                .as_ref()
                .and_then(|s| report.files.path(s.file))
                .map(str::to_owned),
            message: f.message.clone(),
        })
        .collect()
}

/// The cache key of a base set: the running engine fingerprint plus a digest of the ledger config the check runs with.
///
/// The engine is frob's rules engine (build fingerprint plus a digest of its rule tables), so a
/// rule that is added, re-versioned or re-leveled misses and recomputes the base (~VNK49V8, ~6M9E4NB).
// frob:ticket 01M42MGPC19KXFQ0DS2F4YA3S9
// frob:ticket 01M4HDXNTJQ77R9Z81VVNK49V8
// frob:ticket 01M6BFHB1VR63SY8VFQ6M9E4NB
#[must_use]
pub fn cache_key(ledger: &LedgerConfig) -> String {
    let engine = frob_check::Frob::new(frob_check::CheckOptions::default()).rules_engine();
    cache_key_for(&engine, ledger)
}

/// [`cache_key`] under an explicit engine fingerprint (a filename-safe digest of engine and config).
fn cache_key_for(engine: &str, ledger: &LedgerConfig) -> String {
    let mut h = blake3::Hasher::new();
    h.update(engine.as_bytes());
    h.update(b"\0");
    h.update(format!("{ledger:?}").as_bytes());
    let digest = h.finalize().to_hex();
    format!("{}-{}", env!("CARGO_PKG_VERSION"), &digest.as_str()[..16])
}

/// A digest of the base tree with the ledger directory removed (frob:ticket 01M4CTDXHZ5B85NXCN1KJ95784).
///
/// Every ticket write is a new base commit in trunk mode, so the commit oid
/// never repeats; this digest does, as long as no code file, mode or path changed.
///
/// # Errors
/// Fails when `git ls-tree` cannot list `oid`.
// frob:ticket 01M91ZM3BD3V6M4CD645PKDNQN
pub fn code_tree_key(
    wt: &Repo,
    wt_path: &Path,
    oid: &str,
    ledger: &LedgerConfig,
) -> Result<String, LandError> {
    let listing = git(wt, wt_path, &["ls-tree", "-r", "-z", oid])?;
    if !listing.ok() {
        return Err(LandError::Config(format!(
            "could not list base {oid}: {}",
            listing.text
        )));
    }
    let mut h = blake3::Hasher::new();
    let mut kept = 0_usize;
    for line in listing.stdout.split('\0').filter(|l| !l.is_empty()) {
        let path = line.split_once('\t').map_or("", |(_, p)| p);
        if !ledger.is_ledger_path(path) {
            h.update(line.as_bytes());
            h.update(b"\0");
            kept += 1;
        }
    }
    tracing::debug!(oid, kept, "land base code tree digest");
    Ok(h.finalize().to_hex().as_str()[..32].to_owned())
}

/// The unscoped findings at the base commit `oid`, from the cache or a fresh run.
///
/// The cache (under [`code_tree_key`]) holds only what the ledger cannot change: findings
/// located outside the ledger directory, and the findings only the tool stages produce (tools
/// do not read the ledger). Everything else, ledger-located and location-less (the PM, TICK
/// and REL repository-level findings), is recomputed for the exact `oid` by a pass without the
/// tool stages; the shared file cache makes that pass cheap. On a miss the full run adds the
/// tool-only findings, found as what the full run has beyond the exact pass.
///
/// # Errors
/// Fails when the base cannot be listed, checked out or checked.
pub fn base_findings(
    wt: &Repo,
    wt_path: &Path,
    oid: &str,
    ledger: &LedgerConfig,
) -> Result<Vec<FindingNote>, LandError> {
    let key = cache_key(ledger);
    // frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
    // The same commit under the same engine and config: nothing to recompute, no checkout, no lock.
    let full_path = full_cache_path(wt, oid, &key);
    if let Some(found) = read_full_cache(&full_path, oid, &key, now_unix()) {
        tracing::info!(
            oid,
            found = found.len(),
            "land base findings reused for the same base sha"
        );
        return Ok(found);
    }
    let found = base_findings_by_tree(wt, wt_path, oid, ledger, &key)?;
    write_full_cache(&full_path, oid, &key, &found, now_unix());
    Ok(found)
}

/// The findings at `oid` from the code-tree cache or a fresh run (see [`base_findings`]).
fn base_findings_by_tree(
    wt: &Repo,
    wt_path: &Path,
    oid: &str,
    ledger: &LedgerConfig,
    key: &str,
) -> Result<Vec<FindingNote>, LandError> {
    let key = key.to_owned();
    let tree = code_tree_key(wt, wt_path, oid, ledger)?;
    let cache = wt
        .common_dir()
        .join(gob_cache::SHARED_DIR)
        .join(LAND_BASE_DIR)
        .join(format!("{tree}-{key}.json"));
    let stable = |n: &FindingNote| n.path.as_deref().is_some_and(|p| !ledger.is_ledger_path(p));
    // frob:ticket 01M4D6NTFHJT2BRA8VCRD8WDJ4
    // One lock and one checkout serve both passes of a cache miss.
    let base = BaseCheckout::open(wt, wt_path, oid)?;
    let exact = base.run(ledger, true)?;
    let mut exact_rest: Vec<FindingNote> = exact.into_iter().filter(|n| !stable(n)).collect();
    if let Some(set) = read_cache(&cache, &tree, &key) {
        tracing::info!(
            oid,
            tree,
            cached = set.findings.len(),
            exact = exact_rest.len(),
            "land base set from cache"
        );
        let mut findings = set.findings;
        findings.append(&mut exact_rest);
        return Ok(findings);
    }
    tracing::info!(oid, "land base cache miss; full pass in the same checkout");
    let all = base.run(ledger, false)?;
    let mut cached: Vec<FindingNote> = all.iter().filter(|n| stable(n)).cloned().collect();
    // Tool-only findings: what the full run has beyond the exact pass, as a multiset.
    let mut budget = counts(&exact_rest);
    for n in all.into_iter().filter(|n| !stable(n)) {
        match budget.get_mut(n.fingerprint.as_str()) {
            Some(left) if *left > 0 => *left -= 1,
            _ => cached.push(n),
        }
    }
    let mut findings = cached.clone();
    findings.append(&mut exact_rest);
    write_cache(
        &cache,
        &BaseSet {
            oid: tree,
            key,
            findings: cached,
        },
    );
    Ok(findings)
}

/// Directory (under `<common>/frob/`) of the whole-set cache per base commit.
///
/// Not prefixed `land-base-`: the garbage collector sweeps that prefix as abandoned checkouts.
const LAND_FINDINGS_DIR: &str = "land-findings";

/// How long a whole-set cache entry is trusted: ledger findings can depend on the date
/// (staleness, due dates), so an old entry recomputes.
const FULL_CACHE_TTL_SECS: i64 = 15 * 60;

/// A whole base set of one commit, with when it was computed.
// frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
#[derive(Debug, Serialize, Deserialize)]
struct FullSet {
    /// The base commit the set belongs to.
    oid: String,
    /// Engine and config key it was computed under.
    key: String,
    /// Unix seconds when it was computed.
    created: i64,
    /// Every finding of the unscoped check at that commit.
    findings: Vec<FindingNote>,
}

/// Current unix seconds.
fn now_unix() -> i64 {
    use gob_time::Clock as _;
    gob_time::SystemClock.now().unix()
}

/// Where the whole set of base commit `oid` under `key` is cached.
fn full_cache_path(wt: &Repo, oid: &str, key: &str) -> PathBuf {
    wt.common_dir()
        .join(gob_cache::SHARED_DIR)
        .join(LAND_FINDINGS_DIR)
        .join(format!("{oid}-{key}.json"))
}

/// Read a whole-set entry; any mismatch, damage, future timestamp or age past the TTL is a miss (fail closed).
// frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
fn read_full_cache(path: &Path, oid: &str, key: &str, now: i64) -> Option<Vec<FindingNote>> {
    let text = gob_fs::read_regular_capped(path, MAX_CACHE_BYTES).ok()??;
    let set: FullSet = serde_json::from_str(&text).ok()?;
    let age = now.checked_sub(set.created)?;
    (set.oid == oid && set.key == key && (0..=FULL_CACHE_TTL_SECS).contains(&age))
        .then_some(set.findings)
}

/// Delete every file of `dir` other than `keep`: only the latest base is useful.
// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
fn prune_siblings(dir: &Path, keep: &Path) {
    gob_fs::dir_entries(dir)
        .into_iter()
        .flatten()
        .filter(|e| e.path() != keep)
        .for_each(|e| {
            gob_fs::remove_file_if_present(&e.path()).ok();
        });
}

/// Write `json` atomically at `path`, creating `dir` first.
// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
fn store_json(
    dir: &Path,
    path: &Path,
    json: Result<String, serde_json::Error>,
) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let json = json.map_err(std::io::Error::other)?;
    gob_fs::write_atomic(path, json.as_bytes())
}

/// Replace the whole-set directory's contents with this entry (only the latest base is useful); failures are logged.
// frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
fn write_full_cache(path: &Path, oid: &str, key: &str, findings: &[FindingNote], now: i64) {
    let Some(dir) = path.parent() else { return };
    let set = FullSet {
        oid: oid.to_owned(),
        key: key.to_owned(),
        created: now,
        findings: findings.to_vec(),
    };
    let stored = store_json(dir, path, serde_json::to_string(&set));
    finish_full_cache(stored, dir, path);
}

/// Log how the whole-set write went and, when it landed, drop the other bases' files.
// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
fn finish_full_cache(stored: std::io::Result<()>, dir: &Path, path: &Path) {
    match stored {
        Ok(()) => prune_siblings(dir, path),
        Err(e) => {
            tracing::warn!(path = %Shown::of(path), error = %e, "land base findings not cached");
        }
    }
}

/// The most a cached base set is read from disk.
const MAX_CACHE_BYTES: u64 = 64 * 1024 * 1024;

/// Read a cached set, ignoring a missing, unreadable or mismatched file.
fn read_cache(path: &Path, oid: &str, key: &str) -> Option<BaseSet> {
    let text = gob_fs::read_regular_capped(path, MAX_CACHE_BYTES).ok()??;
    match serde_json::from_str::<BaseSet>(&text) {
        Ok(set) if set.oid == oid && set.key == key => Some(set),
        Ok(_) | Err(_) => {
            tracing::warn!(path = %Shown::of(path), "land base cache unusable; recomputing");
            None
        }
    }
}

/// Replace the cache directory's contents with `set` (only the latest base is useful); failures are logged.
// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
fn write_cache(path: &Path, set: &BaseSet) {
    let Some(dir) = path.parent() else { return };
    // Other bases' files go; the target stays until the atomic replace below, so a peer reading
    // the same base never sees it missing or torn.
    prune_siblings(dir, path);
    match store_json(dir, path, serde_json::to_string(set)) {
        Ok(()) => tracing::info!(path = %Shown::of(path), "land base set cached"),
        Err(e) => tracing::warn!(path = %Shown::of(path), error = %e, "land base set not cached"),
    }
}

/// Directory (under `<common>/frob/`) of the persistent ratchet base checkout.
///
/// The name deliberately does not start with `land-base-`, the prefix the garbage
/// collector sweeps as abandoned per-process checkouts.
pub const BASE_CHECKOUT_DIR: &str = "land-checkout";

// Build-directory isolation lives in frob-worktree so `frob work` and land use one implementation
// (frob:ticket 01M4S28S5N358QCYR9A4XM1NC0).
pub use frob_worktree::work::isolate_build_dir;

/// The persistent checkout path and its lock path for the repository whose git dir is `common`.
fn base_checkout_paths(common: &Path) -> (PathBuf, PathBuf) {
    let frob = common.join("frob");
    (
        frob.join(BASE_CHECKOUT_DIR),
        frob.join(format!("{BASE_CHECKOUT_DIR}.lock")),
    )
}

// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
/// Detach the checkout at `dir` to `oid`; false when git could not move it.
fn move_checkout(wt: &Repo, dir: &Path, oid: &str) -> bool {
    git(
        wt,
        dir,
        &["checkout", "--detach", "--force", "--quiet", oid],
    )
    .as_ref()
    .is_ok_and(crate::git::GitRun::ok)
}

// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
/// The cleanup after a reuse attempt: a reused checkout loses untracked leftovers of an earlier check
/// (ignored files such as `target/` stay); an unusable one is unregistered so it can be recreated.
fn tidy_checkout(
    wt: &Repo,
    wt_path: &Path,
    dir: &Path,
    dir_text: &str,
    oid: &str,
    (present, reused): (bool, bool),
) {
    match (present, reused) {
        (true, true) => {
            git(wt, dir, &["clean", "-fdq"]).ok();
            tracing::info!(oid, dir = %Shown::of(dir), "land base checkout reused");
        }
        (true, false) => {
            tracing::warn!(dir = %Shown::of(dir), "land base checkout unusable; recreating");
            git(wt, wt_path, &["worktree", "remove", "--force", dir_text]).ok();
        }
        (false, _) => {}
    }
}

/// Move the persistent base checkout to `oid`, creating it on first use or when it is unusable.
///
/// A stable path keeps cargo's path-dependent fingerprints of the workspace crates valid from
/// one land to the next, which a fresh per-process directory never did.
// frob:ticket 01MB7YCENPX7Z6T4RXPV85K8FE
fn checkout_base(wt: &Repo, wt_path: &Path, dir: &Path, oid: &str) -> Result<(), LandError> {
    let dir_text = Shown::with_home(dir, None).to_string();
    let present = dir.join(".git").exists();
    let reused = present && move_checkout(wt, dir, oid);
    tidy_checkout(wt, wt_path, dir, &dir_text, oid, (present, reused));
    if reused {
        return Ok(());
    }
    gob_fs::remove_dir_all_if_present(dir).ok();
    git(wt, wt_path, &["worktree", "prune"]).ok();
    let add = git(
        wt,
        wt_path,
        &["worktree", "add", "--detach", "--force", &dir_text, oid],
    )?;
    if !add.ok() {
        return Err(LandError::Config(format!(
            "could not check out base {oid} to compute the ratchet: {}",
            add.text
        )));
    }
    // frob:ticket 01M4MNBNM0WGTXGH93PEV48F78
    let aged = frob_worktree::normalize_mtimes(wt, dir);
    tracing::info!(oid, dir = %Shown::of(dir), aged, "land base checkout created");
    Ok(())
}

/// The persistent base checkout, locked and moved to one commit, for as many check passes as needed.
struct BaseCheckout {
    /// The checkout directory.
    dir: PathBuf,
    /// Holds the exclusive checkout lock until the value is dropped.
    _guard: std::fs::File,
}

impl BaseCheckout {
    /// Lock the persistent base checkout and move it to `oid` once.
    fn open(wt: &Repo, wt_path: &Path, oid: &str) -> Result<Self, LandError> {
        let common = wt.common_dir();
        let (dir, lock) = base_checkout_paths(common);
        if let Some(parent) = dir.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| LandError::Config(format!("{}: {e}", Shown::of(parent))))?;
        }
        let guard = crate::git::lock_exclusive(&lock)?;
        checkout_base(wt, wt_path, &dir, oid)?;
        frob_worktree::work::own_land_build_dir(common, &dir);
        Ok(Self { dir, _guard: guard })
    }

    /// Run the unscoped check in the checkout, without the tool stages when `skip_tools`.
    ///
    /// Refuses when a sibling run failed, so no base set built without its findings is cached or compared.
    // frob:ticket 01M9TY86KFYMF49J3CF0H391B2
    fn run(&self, ledger: &LedgerConfig, skip_tools: bool) -> Result<Vec<FindingNote>, LandError> {
        let result = frob_check::run(
            &self.dir,
            &CheckOptions {
                ledger: Some(ledger.clone()),
                skip_telemetry: true,
                skip_tools,
                ..CheckOptions::default()
            },
        );
        let found = notes(&result?);
        if let Some(refusal) = sibling_failure(&found) {
            return Err(refusal);
        }
        Ok(found)
    }
}

/// The refusal for a base run whose sibling (`SIB001`) failed, naming the sibling and the cause; `None` when none did.
///
/// A base set missing a sibling's findings would make every one of them read as new at the head.
// frob:ticket 01M9TY86KFYMF49J3CF0H391B2
fn sibling_failure(found: &[FindingNote]) -> Option<LandError> {
    let broken: Vec<&str> = found
        .iter()
        .filter(|n| n.rule == "SIB001")
        .map(|n| n.message.as_str())
        .collect();
    if broken.is_empty() {
        return None;
    }
    Some(crate::error::needs_action(
        "E-LAND-BASE-SIBLING",
        format!(
            "the base check could not be compared because a sibling run failed, so its findings would all read as new: {}",
            broken.join("; ")
        ),
        "fix or re-run the sibling (a timed-out sibling is retried once at [check] sibling_retry_factor times the bound; raise [check] sibling_timeout_secs or set FROB_SIBLING_TIMEOUT_SECS for this land) and land again",
    ))
}

/// The ratchet's decision for one land.
#[derive(Debug, Default)]
pub(crate) struct Verdict {
    /// Blocking findings absent from the base: ticket-only findings and head findings the base lacks.
    pub new: Vec<FindingNote>,
    /// Blocking head findings already on the base.
    pub pre_existing: Vec<FindingNote>,
    /// Base findings no longer present at the head.
    pub resolved: Vec<FindingNote>,
    /// Findings of the ticket-scoped run below the gate (counted in the refusal).
    pub non_blocking: usize,
}

/// Notes of the findings of `report` that fail the gate (its own `fail_on` predicate, one finding at a time).
pub(crate) fn blocking(report: &CheckReport) -> Vec<FindingNote> {
    if report.exit_code() == gob_diagnostics::ExitCode::Ok {
        return Vec::new();
    }
    report
        .findings
        .iter()
        .zip(notes(report))
        .filter(|(f, _)| {
            gob_diagnostics::fail_on(
                std::slice::from_ref(*f),
                report.fail_on.threshold(),
                report.fail_on_unresolved,
            ) != gob_diagnostics::ExitCode::Ok
        })
        .map(|(_, n)| n)
        .collect()
}

// frob:ticket 01M4MH62H1AE14Z472QDSD1QBK
/// Blocking findings of an unscoped `report` that the `base` set does not absorb (multiset comparison); the merge train's verdict.
pub(crate) fn new_blocking(report: &CheckReport, base: &[FindingNote]) -> Vec<FindingNote> {
    without_base(blocking(report), base)
}

/// The `found` findings the `base` set does not absorb (multiset comparison); re-ratchets stored findings with no re-run.
pub(crate) fn without_base(found: Vec<FindingNote>, base: &[FindingNote]) -> Vec<FindingNote> {
    let mut budget = counts(base);
    found
        .into_iter()
        .filter(|n| match budget.get_mut(n.fingerprint.as_str()) {
            Some(left) if *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// Decide the ratchet: compare the unscoped `head` run with the unscoped `base` set, and add the
/// ticket-only blocking findings of the `scoped` run (a located finding the unscoped run lacks, or a
/// location-free one of a rule the unscoped run never produces, such as SCOPE001); a location-free
/// finding of a rule both runs produce is judged on the unscoped side only, so repository-level text
/// that differs between the two runs cannot read as new.
pub(crate) fn verdict(scoped: &CheckReport, head: &CheckReport, base: &[FindingNote]) -> Verdict {
    let mut budget = counts(base);
    let head_notes = notes(head);
    let head_fps: HashSet<&str> = head_notes.iter().map(|n| n.fingerprint.as_str()).collect();
    let head_rules: HashSet<&str> = head_notes.iter().map(|n| n.rule.as_str()).collect();
    let scoped_blocking = blocking(scoped);
    let mut out = Verdict {
        non_blocking: scoped.findings.len() - scoped_blocking.len(),
        ..Verdict::default()
    };
    let mut seen = HashSet::new();
    for n in scoped_blocking {
        let ticket_only = !head_fps.contains(n.fingerprint.as_str())
            && (n.path.is_some() || !head_rules.contains(n.rule.as_str()));
        if ticket_only && seen.insert(n.fingerprint.clone()) {
            // A tool stage of the scoped run can report a finding the base already has.
            match budget.get_mut(n.fingerprint.as_str()) {
                Some(left) if *left > 0 => {
                    *left -= 1;
                    out.pre_existing.push(n);
                }
                _ => out.new.push(n),
            }
        }
    }
    // Multiset comparison: each base occurrence of a fingerprint absorbs one head occurrence.
    for n in blocking(head) {
        match budget.get_mut(n.fingerprint.as_str()) {
            Some(left) if *left > 0 => {
                *left -= 1;
                out.pre_existing.push(n);
            }
            _ => out.new.push(n),
        }
    }
    let mut head_left = counts(&head_notes);
    for n in base {
        match head_left.get_mut(n.fingerprint.as_str()) {
            Some(left) if *left > 0 => *left -= 1,
            _ => out.resolved.push(n.clone()),
        }
    }
    out
}

/// How many times each fingerprint occurs in `notes`.
fn counts(notes: &[FindingNote]) -> HashMap<&str, usize> {
    let mut m = HashMap::new();
    for n in notes {
        *m.entry(n.fingerprint.as_str()).or_insert(0) += 1;
    }
    m
}

#[cfg(test)]
mod full_cache_tests {
    use super::*;

    fn note(f: &str) -> FindingNote {
        FindingNote {
            fingerprint: f.to_owned(),
            rule: "R".to_owned(),
            path: None,
            message: String::new(),
        }
    }

    // frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
    // frob:tests crates/frob-land/src/ratchet.rs::read_full_cache
    #[test]
    fn a_whole_set_is_reused_for_the_same_commit_and_key_only() {
        let dir = tempfile::tempdir().expect("tmp");
        let path = dir.path().join("land-findings").join("a-k.json");
        write_full_cache(&path, "a", "k", &[note("x")], 1000);
        assert_eq!(
            read_full_cache(&path, "a", "k", 1010).expect("hit")[0].fingerprint,
            "x"
        );
        assert!(
            read_full_cache(&path, "b", "k", 1010).is_none(),
            "other commit"
        );
        assert!(
            read_full_cache(&path, "a", "k2", 1010).is_none(),
            "other key"
        );
        assert!(
            read_full_cache(&path, "a", "k", 1000 + FULL_CACHE_TTL_SECS + 1).is_none(),
            "expired"
        );
        assert!(
            read_full_cache(&path, "a", "k", 900).is_none(),
            "clock went back"
        );
        std::fs::write(&path, "{").expect("damage");
        assert!(read_full_cache(&path, "a", "k", 1010).is_none(), "damaged");
    }

    // frob:ticket 01MA4TXTQB0WATVR8FBNFACGZQ
    // frob:tests crates/frob-land/src/ratchet.rs::write_full_cache
    #[test]
    fn writing_a_new_commit_drops_the_older_entry() {
        let dir = tempfile::tempdir().expect("tmp");
        let d = dir.path().join("land-findings");
        let (a, b) = (d.join("a-k.json"), d.join("b-k.json"));
        write_full_cache(&a, "a", "k", &[], 1);
        write_full_cache(&b, "b", "k", &[], 2);
        assert!(!a.exists() && b.exists());
    }
}

#[cfg(test)]
mod count_tests {
    use super::*;

    /// Stage everything in the worktree `d` of `repo` and commit it as `msg`.
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    fn commit_all(repo: &Repo, d: &Path, msg: &str) {
        for args in [vec!["add", "-A"], vec!["commit", "-q", "-m", msg]] {
            assert!(git(repo, d, &args).expect("git").ok());
        }
    }

    // frob:ticket 01M91ZM3BD3V6M4CD645PKDNQN
    // frob:ticket 01MA0G56B6WESXD6NHGY64FP7G
    // frob:tests crates/frob-land/src/ratchet.rs::code_tree_key
    #[test]
    fn the_tree_key_ignores_a_ledger_dir_whose_name_git_would_quote() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (d, repo) = (tmp.path(), Repo::init(tmp.path()).expect("init"));
        let cfg = LedgerConfig {
            dir: "t\u{ef}ckets".to_owned(),
            ..LedgerConfig::default()
        };
        for kv in [["user.name", "T"], ["user.email", "t@example.com"]] {
            assert!(
                git(&repo, d, &["config", kv[0], kv[1]])
                    .expect("config")
                    .ok()
            );
        }
        std::fs::write(d.join("code.rs"), "x\n").expect("code");
        commit_all(&repo, d, "code");
        let before = code_tree_key(&repo, d, "HEAD", &cfg).expect("key");
        std::fs::create_dir(d.join(&cfg.dir)).expect("ledger dir");
        std::fs::write(d.join(&cfg.dir).join("a.md"), "t\n").expect("ledger file");
        commit_all(&repo, d, "ledger");
        assert_eq!(code_tree_key(&repo, d, "HEAD", &cfg).expect("key"), before);
        std::fs::write(d.join("code.rs"), "y\n").expect("code");
        commit_all(&repo, d, "code2");
        assert_ne!(code_tree_key(&repo, d, "HEAD", &cfg).expect("key"), before);
    }

    fn note(fp: &str) -> FindingNote {
        FindingNote {
            fingerprint: fp.to_owned(),
            rule: "X001".to_owned(),
            path: Some("a.rs".to_owned()),
            message: "m".to_owned(),
        }
    }

    // frob:tests crates/frob-land/src/ratchet.rs::counts
    #[test]
    fn counts_are_per_fingerprint_multiplicities() {
        let notes = [note("x"), note("x"), note("y")];
        let c = counts(&notes);
        assert_eq!((c["x"], c["y"]), (2, 1));
    }

    // frob:tests crates/frob-land/src/ratchet.rs::cache_key
    #[test]
    fn the_base_key_is_scoped_to_the_rules_digest() {
        // frob:ticket 01M6BFHB1VR63SY8VFQ6M9E4NB
        let cfg = LedgerConfig::default();
        let engine = frob_check::Frob::new(frob_check::CheckOptions::default()).rules_engine();
        assert!(engine.contains("/rules-"), "engine {engine}");
        assert_eq!(cache_key(&cfg), cache_key_for(&engine, &cfg));
        let swapped = engine.replacen("/rules-", "/rules-x", 1);
        assert_ne!(cache_key(&cfg), cache_key_for(&swapped, &cfg));
    }

    // frob:tests crates/frob-land/src/ratchet.rs::sibling_failure
    #[test]
    fn a_failed_sibling_in_the_base_run_refuses_instead_of_comparing() {
        // frob:ticket 01M9TY86KFYMF49J3CF0H391B2
        let mut sib = note("s");
        sib.rule = "SIB001".to_owned();
        sib.message = "grimble ran but did not finish (timeout): killed after 60s".to_owned();
        assert!(sibling_failure(&[note("x")]).is_none());
        let err = sibling_failure(&[note("x"), sib]).expect("refusal");
        let text = err.to_string();
        assert!(
            text.contains("grimble") && text.contains("timeout"),
            "{text}"
        );
    }

    // frob:tests crates/frob-land/src/ratchet.rs::cache_key
    #[test]
    fn a_new_engine_invalidates_the_cached_base_set() {
        // frob:ticket 01M4HDXNTJQ77R9Z81VVNK49V8
        let cfg = LedgerConfig::default();
        let old = cache_key_for("gob-cache/0.532.0/exe:1-1", &cfg);
        let new = cache_key_for("gob-cache/0.532.0/exe:2-2", &cfg);
        assert_eq!(old, cache_key_for("gob-cache/0.532.0/exe:1-1", &cfg));
        assert_ne!(old, new, "same version, rebuilt binary");
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("s.json");
        let set = BaseSet {
            oid: "o".to_owned(),
            key: old.clone(),
            findings: vec![note("x")],
        };
        write_cache(&path, &set);
        assert!(read_cache(&path, "o", &old).is_some());
        assert!(read_cache(&path, "o", &new).is_none());
    }

    // frob:tests crates/frob-land/src/ratchet.rs::cache_key
    #[test]
    fn a_config_change_invalidates_the_cached_base_set() {
        let a = LedgerConfig::default();
        let b = LedgerConfig {
            dir: "other".to_owned(),
            ..LedgerConfig::default()
        };
        assert_eq!(cache_key(&a), cache_key(&a));
        assert_ne!(cache_key(&a), cache_key(&b));
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("s.json");
        let set = BaseSet {
            oid: "o".to_owned(),
            key: cache_key(&a),
            findings: vec![note("x")],
        };
        write_cache(&path, &set);
        assert!(read_cache(&path, "o", &cache_key(&a)).is_some());
        assert!(read_cache(&path, "o", &cache_key(&b)).is_none());
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use frob_worktree::work::SHARED_TARGET_DIR;

    // frob:tests crates/frob-worktree/src/work.rs::isolate_build_dir
    #[test]
    fn a_legacy_shared_target_link_is_removed_and_a_real_target_is_kept() {
        // frob:ticket 01M6812E1C7E0EFX0G26DH06AQ
        let tmp = tempfile::tempdir().expect("tempdir");
        let shared = tmp
            .path()
            .join("common")
            .join("frob")
            .join(SHARED_TARGET_DIR);
        std::fs::create_dir_all(&shared).expect("shared");
        let (a, b) = (tmp.path().join("a"), tmp.path().join("b"));
        for d in [&a, &b] {
            std::fs::create_dir_all(d).expect("dir");
            std::os::unix::fs::symlink(&shared, d.join("target")).expect("legacy link");
        }
        isolate_build_dir(&a);
        assert!(
            std::fs::read_link(a.join("target")).is_err(),
            "link removed"
        );
        // Concurrent worktree builds no longer touch each other's target or the land checkout's.
        std::fs::create_dir_all(a.join("target")).expect("cargo makes its own");
        std::fs::write(a.join("target").join("stale"), "x").expect("write");
        assert!(!shared.join("stale").exists());
        assert!(!b.join("target").join("stale").exists());
        // A real directory is never replaced or emptied.
        isolate_build_dir(&a);
        assert!(a.join("target").join("stale").is_file());
        // A missing target stays missing; cargo creates it.
        let c = tmp.path().join("c");
        std::fs::create_dir_all(&c).expect("dir");
        isolate_build_dir(&c);
        assert!(!c.join("target").exists());
    }

    // frob:tests crates/frob-worktree/src/work.rs::own_land_build_dir
    #[test]
    fn the_land_checkout_builds_in_its_own_target_apart_from_ticket_worktrees() {
        // frob:ticket 01M6812E1C7E0EFX0G26DH06AQ
        let tmp = tempfile::tempdir().expect("tempdir");
        let (common, wt, land) = (
            tmp.path().join("common"),
            tmp.path().join("wt"),
            tmp.path().join("land"),
        );
        for d in [&common, &wt, &land] {
            std::fs::create_dir_all(d).expect("dir");
        }
        // The old layout: the land checkout linked to the ticket-shared target.
        let legacy = common.join("frob").join(SHARED_TARGET_DIR);
        std::fs::create_dir_all(&legacy).expect("legacy");
        std::os::unix::fs::symlink(&legacy, land.join("target")).expect("legacy link");
        frob_worktree::work::own_land_build_dir(&common, &land);
        let own = std::fs::read_link(land.join("target")).expect("link");
        assert!(own.ends_with(frob_worktree::work::LAND_CHECKOUT_TARGET_DIR));
        // A ticket worktree's build output cannot reach the land checkout.
        std::fs::create_dir_all(wt.join("target")).expect("own");
        std::fs::write(wt.join("target").join("stale"), "x").expect("write");
        assert!(!land.join("target").join("stale").exists());
        // Idempotent: a second open keeps the warm directory and its contents.
        std::fs::write(land.join("target").join("warm"), "x").expect("write");
        frob_worktree::work::own_land_build_dir(&common, &land);
        assert!(land.join("target").join("warm").is_file());
    }

    // frob:tests crates/frob-land/src/ratchet.rs::base_checkout_paths
    #[test]
    fn the_base_checkout_path_is_stable_and_outside_the_gc_swept_prefix() {
        let (dir, lock) = base_checkout_paths(Path::new("/g"));
        assert_eq!(dir, Path::new("/g/frob").join(BASE_CHECKOUT_DIR));
        assert_ne!(dir, lock);
        assert!(!BASE_CHECKOUT_DIR.starts_with("land-base-"));
    }
}

#[cfg(test)]
mod scope_tests {
    use super::*;
    use gob_git::{ChangeKind, ChangedPath};

    fn at(fp: &str, path: Option<&str>) -> FindingNote {
        FindingNote {
            fingerprint: fp.to_owned(),
            rule: "X001".to_owned(),
            path: path.map(str::to_owned),
            message: "m".to_owned(),
        }
    }

    fn change(path: &str, kind: ChangeKind) -> ChangedPath {
        ChangedPath {
            path: path.to_owned(),
            kind,
        }
    }

    fn cone() -> BTreeSet<String> {
        ["src/a.rs", "src/dep.rs"].map(str::to_owned).into()
    }

    // frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
    // frob:tests crates/frob-land/src/ratchet.rs::judged_paths
    // frob:tests crates/frob-land/src/ratchet.rs::change_is_scoped
    #[test]
    fn a_diff_inside_its_cone_is_judged_on_the_cone_and_its_fragments() {
        let ledger = LedgerConfig::default();
        let diff = [
            change("src/a.rs", ChangeKind::Modified),
            change("changelog.d/X.fixed.md", ChangeKind::Added),
            change("tickets/T.md", ChangeKind::Modified),
        ];
        let judged = judged_paths(&diff, Some(&cone()), &ledger).expect("scoped");
        assert!(judged.contains("src/a.rs") && judged.contains("src/dep.rs"));
        assert!(judged.contains("changelog.d/X.fixed.md"));
        assert!(
            !judged.contains("tickets/T.md"),
            "ledger paths are judged by rule, not listed"
        );
    }

    // frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
    // frob:tests crates/frob-land/src/ratchet.rs::judged_paths
    // frob:tests crates/frob-land/src/ratchet.rs::repo_wide_input
    #[test]
    fn an_unknown_cone_or_a_diff_past_it_judges_everything() {
        let ledger = LedgerConfig::default();
        let inside = [change("src/a.rs", ChangeKind::Modified)];
        assert!(judged_paths(&inside, None, &ledger).is_none(), "no cone");
        for past in [
            change("src/other.rs", ChangeKind::Modified),
            change("src/a.rs", ChangeKind::Deleted),
            change("Cargo.lock", ChangeKind::Modified),
            change("crates/x/Cargo.toml", ChangeKind::Modified),
            change("model/a.grmb", ChangeKind::Modified),
            change("README.md", ChangeKind::Modified),
        ] {
            let diff = [inside[0].clone(), past.clone()];
            assert!(
                judged_paths(&diff, Some(&cone()), &ledger).is_none(),
                "{past:?}"
            );
        }
    }

    // frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
    // frob:tests crates/frob-land/src/ratchet.rs::split_out_of_scope
    #[test]
    fn only_a_finding_located_in_an_ordinary_file_outside_the_cone_is_deferred() {
        let ledger = LedgerConfig::default();
        let new = vec![
            at("in", Some("src/a.rs")),
            at("dep", Some("src/dep.rs")),
            at("far", Some("src/far.rs")),
            at("repo", None),
            at("ledger", Some("tickets/T.md")),
            at("model", Some("model/a.grmb")),
            at("root", Some("frob.toml")),
        ];
        let judged = cone();
        let (refused, deferred) = split_out_of_scope(new.clone(), Some(&judged), &ledger);
        let fps = |v: &[FindingNote]| v.iter().map(|n| n.fingerprint.clone()).collect::<Vec<_>>();
        assert_eq!(fps(&deferred), ["far"]);
        assert_eq!(
            fps(&refused),
            ["in", "dep", "repo", "ledger", "model", "root"]
        );
        // Fail closed: with no judged set the scoped verdict is the full one.
        let (all, none) = split_out_of_scope(new.clone(), None, &ledger);
        assert_eq!((all, none.len()), (new, 0));
    }

    // frob:ticket 01MA0KCFXTTSDNAESG8MKM2DQR
    // frob:tests crates/frob-land/src/ratchet.rs::split_out_of_scope
    #[test]
    fn the_scoped_and_full_verdicts_agree_on_every_finding_inside_the_cone() {
        let ledger = LedgerConfig::default();
        let full = vec![
            at("a", Some("src/a.rs")),
            at("b", Some("src/b.rs")),
            at("c", None),
            at("d", Some("src/dep.rs")),
        ];
        let judged = cone();
        let (refused, deferred) = split_out_of_scope(full.clone(), Some(&judged), &ledger);
        let inside: Vec<FindingNote> = full
            .iter()
            .filter(|n| n.path.as_deref().is_none_or(|p| judged.contains(p)))
            .cloned()
            .collect();
        assert_eq!(refused, inside);
        assert_eq!(refused.len() + deferred.len(), full.len());
    }
}
