//! grimble as a [`gob_check::Product`]: the `.grmb` model files, the MDL rule group and the
//! exceptions written in the model.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use gob_check::{
    CheckError, CollectCx, Collected, FileCheck, NoScope, Product, RepoGroup, RuleSet, Snapshot,
};
use gob_rules::{
    BoundException, ExceptionCtx, ExceptionKind, Finding, Registry, Resolved, RuleDef, RuleMeta,
    Severity, Tier,
};
use gob_text::{FileInterner, Span};
use grimble_arch::{ArchInput, ArchReport};
use grimble_ci::{CiConfig, CiInput, CiReport};
use grimble_lints::pass::PathReport;
use grimble_model::{ModelFiles, check_model, file_table};
use grimble_vet::VetPassReport;

use crate::bind_cache::{self, BindSummary};
use crate::coh_pass::CohPassOptions;
use crate::coh001::CohOptions;
use crate::coh002::Coh002Options;
use crate::coh004::Coh004Options;
use crate::config::{
    CohTable, GrimbleTable, LogTable, PRODUCT, PacksTable, PathTable, RuleOverrides,
};
use crate::fidelity::language_tag;
use crate::layers::ModelLayers;
use crate::model_view::ModelView;
use crate::pack_pass::PackReport;
use crate::report_cache;
use crate::sources::{self, Sources};
use crate::{bind_models, read_models};

/// Extension of a model file.
pub const MODEL_EXTENSION: &str = ".grmb";

/// Thread-safe facts the pipeline reads for applicability and cache keys.
#[derive(Debug, Clone, Copy)]
pub struct GrimbleShared {
    /// `.grmb` files in the walk.
    pub model_files: usize,
}

/// Everything grimble's rules read besides the walk.
pub struct GrimbleInputs {
    /// The raw model files handed to `grimble-model`.
    pub model: ModelFiles,
    /// Items, exceptions and file status derived from them.
    pub view: Arc<ModelView>,
    /// The rows of B, the SYS findings and subject counts (grimble-bind), possibly from the cache.
    pub binding: BindSummary,
    /// The CYCLE, LARGE and DEAD verdicts (grimble-arch), recomputed each run.
    pub arch: ArchReport,
    /// The CI and Dockerfile verdicts (grimble-ci), recomputed each run.
    pub ci: CiReport,
    /// The dependency-vetting verdicts (grimble-vet), recomputed each run.
    pub vet: VetPassReport,
    /// The PATH001 to PATH003 verdicts (grimble-lints), recomputed each run.
    pub path: PathReport,
    /// The TIME001 and TIME002 verdicts (grimble-lints), cached like the PATH report.
    pub time: PathReport,
    /// The PAIR001 verdicts (grimble-lints), cached like the TIME report.
    pub pair: PathReport,
    /// The ERR001 to ERR003 verdicts (grimble-lints), cached like the PAIR report.
    pub err: PathReport,
    /// The RES001 verdicts (grimble-lints), cached like the ERR report.
    pub res: PathReport,
    /// The TYPING004 verdicts (grimble-lints), recomputed each run.
    pub typing: PathReport,
    /// The UNITY201 and UNITY202 verdicts (grimble-lints), cached like the PAIR report.
    pub unity: PathReport,
    /// The COH report (COH002 and COH003 verdicts under the `[coh]` table and the model's layers).
    pub coh: PathReport,
    /// The LOG001 and LOG002 verdicts (direct output outside the logging layer), cached on the `[log]` table digest.
    pub log: PathReport,
    /// The TESTQ001 to TESTQ003 verdicts (test quality), cached with the `TESTQ003` opt-in in the key.
    pub testq: PathReport,
    /// The PACK005 and PACK006 verdicts over the enabled repository packs, recomputed each run.
    pub pack: PackReport,
    /// The `[rules.<id>]` severity overrides of `grimble.toml`.
    pub overrides: RuleOverrides,
    /// The repository `frob-baseline.toml`; tables of other products' rules never match a grimble finding.
    pub baseline: gob_rules::Baseline,
}

/// What a run leaves behind for the document builder: the model view and which exception parked which finding.
#[derive(Default)]
pub(crate) struct Trace {
    /// The view built by the last collection.
    pub view: Option<Arc<ModelView>>,
    /// Files per language tag (`opaque` for unadapted files, `grmb` for models).
    pub languages: BTreeMap<String, usize>,
    /// Finding key (see [`park_key`]) to the id of the exception that suppressed it.
    pub parks: BTreeMap<String, String>,
    /// The rows of B as sibling `bindings` items.
    pub bindings: Vec<serde_json::Value>,
    /// Design status, planning edges and obligations of the planning items.
    pub plan: grimble_bind::plan::PlanReport,
    /// True when the binding result was read from the cache.
    pub bind_cached: bool,
    /// Rules whose whole scope is `NotApplicable` on this model, with the reason.
    pub not_applicable: BTreeMap<String, String>,
    /// The capability matrix cells of the binding.
    pub cells: Vec<grimble_bind::caps::GrantCell>,
    /// Capability matrix cell counts per node, including cells that raise no finding.
    pub matrix: crate::bind_cache::MatrixCounts,
    /// Policy weakened from outside the model, one sentence each.
    pub weakened: Vec<String>,
}

/// The grimble product driving the shared check pipeline.
#[derive(Default)]
pub struct Grimble {
    pub(crate) trace: Mutex<Trace>,
    /// The `--base` ref VET001 and VET003 diff the lockfile against; `None` leaves them not applicable.
    base: Option<String>,
}

impl Grimble {
    /// A fresh product with an empty trace and no base ref.
    pub fn new() -> Self {
        Self::default()
    }

    // frob:ticket 01M6F306HX30VY7VB0CMR46QSC
    /// A fresh product that vets the lockfile against `base` (a git ref) when it is `Some`.
    pub fn with_base(base: Option<String>) -> Self {
        Self {
            base,
            ..Self::default()
        }
    }
}

/// Directive-scanner rules `check_model` also emits for `frob:` and `grimble:` comments in `.grmb` files.
const DIRECTIVE_RULES: [&str; 5] = ["PARSE001", "PARSE002", "DSL001", "DSL002", "DSL003"];

/// Rules the baseline never mutes. VMOD021 fires only on a critical obligation, and a critical shortfall is not
/// baselinable (evidence-strength.md 5: the baseline is an adoption aid, not a waiver). The check has no gate input, so
/// this holds at every gate, which is stricter than the release-only rule; the one exit is an `accept` with an owner
/// and an expiry.
// frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
pub fn never_baselined(rule: &str) -> bool {
    rule == "VMOD021"
}

// frob:ticket 01M48R04HAG82FJV1T77Z6YH8P
// frob:ticket 01M5HJ075VJZAP88EVTCX1MH8C
// frob:ticket 01M5HDAS62G7H4YY9FVG59GJ01
// frob:ticket 01M5HPSP14N3NCX5TNA9XDR1GY
// frob:ticket 01M4MGE2XKGBNJEV1AECPBVHQF
/// The legacy metadata of a declared rule, leaked once per process (the legacy groups hold `&'static`).
fn legacy_meta(def: &'static RuleDef) -> &'static RuleMeta {
    let summary = def.summary();
    Box::leak(Box::new(RuleMeta {
        id: def.id,
        slug: def.slug,
        family: def.family,
        product: PRODUCT,
        severity: def.severity,
        summary,
        explanation: def.doc,
        tier: Tier::Universal,
        scope: def.scope,
        fix: def.fix,
        polarity: def.polarity,
        must_measure: def.must_measure,
        needs: def.needs,
        version: def.version,
        since: def.since,
        module: "grimble",
    }))
}

/// The legacy metadata of the declared rules in `defs`, built on first use.
fn legacy_metas(
    cell: &'static OnceLock<Vec<&'static RuleMeta>>,
    defs: &[&'static RuleDef],
) -> Vec<&'static RuleMeta> {
    cell.get_or_init(|| defs.iter().map(|d| legacy_meta(d)).collect())
        .clone()
}

/// The rules the model group emits: the MDL family declared in `grimble-model`.
fn model_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, grimble_model::rules::METAS)
}

/// The binding rules (the SYS family `grimble-bind` declares).
fn binding_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, grimble_bind::rules::METAS)
}

/// The architecture rules (the CYCLE, LARGE and DEAD families `grimble-arch` declares).
fn arch_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, grimble_arch::rules::METAS)
}

// frob:ticket 01M5KDWHPF5YTVP64PYCXX0FRT
/// The CI workflow and Dockerfile rules `grimble-ci` declares, minus ids `gob-check` already owns.
fn ci_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, grimble_ci::rules::METAS)
}

// frob:ticket 01M5A63T4BZ3XH842F3RDFJ929
/// The dependency-vetting rules (the VET family `grimble-vet` declares).
fn vet_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, grimble_vet::rules::METAS)
}

/// The host-path portability rules (the PATH family `grimble-lints` declares).
fn path_metas() -> Vec<&'static RuleMeta> {
    lint_metas()
        .into_iter()
        .filter(|m| {
            !["TIME", "PAIR", "ERR", "RES", "UNITY", "TYPING"]
                .iter()
                .any(|f| m.id.starts_with(f))
        })
        .collect()
}

/// Every rule `grimble-lints` declares (the PATH, TIME, PAIR, ERR, RES, UNITY and TYPING families).
fn lint_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, grimble_lints::rules::METAS)
}

/// The clock-handling rules (the TIME family `grimble-lints` declares).
fn time_metas() -> Vec<&'static RuleMeta> {
    lint_metas()
        .into_iter()
        .filter(|m| m.id.starts_with("TIME"))
        .collect()
}

// frob:ticket 01M5HJNE91SN4N0MR8GHM30Z1Y
/// The test-quality rules (the TESTQ family `grimble-check` declares).
fn testq_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, crate::rules::METAS)
        .into_iter()
        .filter(|m| m.id.starts_with("TESTQ"))
        .collect()
}

/// The acquire-and-release pairing rules (the PAIR family `grimble-lints` declares).
fn pair_metas() -> Vec<&'static RuleMeta> {
    lint_metas()
        .into_iter()
        .filter(|m| m.id.starts_with("PAIR"))
        .collect()
}

/// The swallowed-error rules (the ERR family `grimble-lints` declares).
fn err_metas() -> Vec<&'static RuleMeta> {
    lint_metas()
        .into_iter()
        .filter(|m| m.id.starts_with("ERR"))
        .collect()
}

/// The resource-lifecycle rules (the RES family `grimble-lints` declares).
fn res_metas() -> Vec<&'static RuleMeta> {
    lint_metas()
        .into_iter()
        .filter(|m| m.id.starts_with("RES"))
        .collect()
}

/// The unvalidated-boundary-cast rules (the TYPING family `grimble-lints` declares).
fn typing_metas() -> Vec<&'static RuleMeta> {
    lint_metas()
        .into_iter()
        .filter(|m| m.id.starts_with("TYPING"))
        .collect()
}

/// The Unity hot-code rules (the UNITY family `grimble-lints` declares).
fn unity_metas() -> Vec<&'static RuleMeta> {
    lint_metas()
        .into_iter()
        .filter(|m| m.id.starts_with("UNITY"))
        .collect()
}

/// The cohesion rules (the COH family this crate declares).
fn coh_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, crate::rules::METAS)
        .into_iter()
        .filter(|m| m.id.starts_with("COH"))
        .collect()
}

/// The direct-output rules (the LOG family this crate declares).
fn log_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, crate::rules::METAS)
        .into_iter()
        .filter(|m| m.id.starts_with("LOG"))
        .collect()
}

/// Every rule grimble reports: the global registry plus the declared MDL, SYS, architecture, path and time rules (for slugs and polarity).
pub(crate) fn registry() -> &'static Registry {
    static CELL: OnceLock<Registry> = OnceLock::new();
    CELL.get_or_init(|| {
        let global = Registry::global();
        let metas = global
            .iter()
            .chain(model_metas())
            .chain(binding_metas())
            .chain(arch_metas())
            .chain(
                ci_metas()
                    .into_iter()
                    .filter(|m| global.by_id(m.id).is_none()),
            )
            .chain(vet_metas())
            .chain(lint_metas())
            .chain(coh_metas())
            .chain(log_metas())
            .chain(
                pack_metas()
                    .into_iter()
                    .filter(|m| global.by_id(m.id).is_none()),
            );
        Registry::from_metas(metas)
    })
}

/// The PACK family `grimble-capabilities` declares; the pack pass evaluates PACK005 and PACK006.
fn pack_metas() -> Vec<&'static RuleMeta> {
    static CELL: OnceLock<Vec<&'static RuleMeta>> = OnceLock::new();
    legacy_metas(&CELL, grimble_capabilities::rules::METAS)
}

/// Run the PACK pass over the packs `grimble.toml` enables under `root`.
fn pack_report(root: &std::path::Path) -> Result<PackReport, gob_config::ConfigError> {
    let table = PacksTable::load(root)?;
    Ok(crate::pack_pass::analyze(
        root,
        &crate::packs::load(root, &table),
        table.enabled.len(),
    ))
}

/// The PACK group: the pack pass findings, with the subjects it examined per rule.
fn pack_group() -> RepoGroup<Grimble> {
    RepoGroup::new(
        "repo:pack",
        pack_metas(),
        |s: &Snapshot<Grimble>, _files: &mut FileInterner| s.inputs.pack.findings.clone(),
    )
    .counting(|s| {
        s.inputs
            .pack
            .subjects
            .iter()
            .map(|(r, n)| (*r, *n))
            .collect()
    })
}

/// The directive-scanner rules `check_model` relays; they are still legacy `RuleMeta` rules.
fn directive_metas() -> Vec<&'static RuleMeta> {
    let registry = Registry::global();
    DIRECTIVE_RULES
        .iter()
        .filter_map(|id| registry.by_id(id))
        .collect()
}

/// The reason the declared rule `def` does not apply on this model, from the binding.
fn inapplicable(_: &Grimble, snap: &Snapshot<Grimble>, def: &'static RuleDef) -> Option<String> {
    snap.inputs
        .binding
        .not_applicable
        .get(def.id)
        .cloned()
        .or_else(|| snap.inputs.arch.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.ci.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.vet.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.path.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.time.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.pair.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.err.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.res.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.typing.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.unity.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.coh.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.log.not_applicable.get(def.id).cloned())
        .or_else(|| snap.inputs.testq.not_applicable.get(def.id).cloned())
}

// frob:ticket 01M4P0SXFYYD9TE4F53NQ5SB96
/// Judge HIST001 and HIST002 from the model and the git history and fold the result into `arch`.
///
/// The history is read here, never inside the cached architecture report, because it moves with the base.
// frob:ticket 01MB9EG957TNBAY8D3XHPVQ1VB
// frob:ticket 01MB9EGDJXPY5WDX75EJ1QPVQP
// frob:ticket 01MBA4S6AFX96MCK0HAEXGXK3P
// frob:ticket 01MBA8SZSTJNVBDGK96YY36KJ5
fn attach_history(
    cx: &CollectCx<'_>,
    digest: &str,
    model: &ModelFiles,
    base: Option<&str>,
    bug_hotspot: bool,
    hist_opts: &gob_git::HistoryOpts,
    arch: &mut ArchReport,
) {
    // The verdicts are pure in the walk digest (paths and model), the window anchor, the HIST004 switch and
    // the `[history]` knobs, so a warm run on an unchanged tree and base replays them without parsing the log.
    let key = history_anchor(&cx.core.root, base).map(|anchor| {
        let knobs = gob_walk::Digest::of(format!("{bug_hotspot}|{hist_opts:?}").as_bytes());
        report_cache::key(
            &format!("arch-hist-{anchor}-{knobs}"),
            digest,
            cx.cache.engine(),
            0,
        )
    });
    let hit = key
        .as_ref()
        .and_then(|k| cx.cache.get_artifact(k))
        .and_then(|b| report_cache::decode_arch(&b));
    let delta = if let Some(delta) = hit {
        tracing::info!("history verdicts reused from cache");
        delta
    } else {
        let mut delta = ArchReport::default();
        history_verdicts(cx, model, base, bug_hotspot, hist_opts, &mut delta);
        if let Some(k) = &key {
            cx.cache.put_artifact(k, &report_cache::encode_arch(&delta));
        }
        delta
    };
    arch.findings.extend(delta.findings);
    arch.subjects.extend(delta.subjects);
    arch.not_applicable.extend(delta.not_applicable);
}

// frob:ticket 01MBA8SZSTJNVBDGK96YY36KJ5
/// The commit the history window of `base` is anchored at, as text; `None` when git cannot say (the verdicts are then not cached).
fn history_anchor(root: &std::path::Path, base: Option<&str>) -> Option<String> {
    let repo = gob_git::Repo::discover(root).ok()?;
    let head = repo.rev_parse("HEAD").ok()?;
    let anchor = match base {
        Some(b) => repo.merge_base("HEAD", b).ok()?.unwrap_or(head),
        None => head,
    };
    Some(anchor.to_string())
}

// frob:ticket 01MBA8SZSTJNVBDGK96YY36KJ5
/// Read the git history and fold the HIST001 to HIST004 verdicts into `arch`.
fn history_verdicts(
    cx: &CollectCx<'_>,
    model: &ModelFiles,
    base: Option<&str>,
    bug_hotspot: bool,
    hist_opts: &gob_git::HistoryOpts,
    arch: &mut ArchReport,
) {
    let paths: Vec<&str> = cx.core.entries.iter().map(|e| e.path.as_str()).collect();
    let engine = cx.cache.engine().to_owned();
    let key = |anchor: &str| report_cache::key("histlog", anchor, &engine, 0);
    let load = |anchor: &str| {
        let bytes = cx.cache.get_artifact(&key(anchor))?;
        String::from_utf8(bytes).ok()
    };
    let store = |anchor: &str, text: &str| cx.cache.put_artifact(&key(anchor), text.as_bytes());
    let memo = gob_git::LogMemo {
        load: &load,
        store: &store,
    };
    match crate::hist_facts::cochange_facts(
        &cx.core.root,
        &paths,
        model,
        base,
        bug_hotspot,
        hist_opts,
        Some(memo),
    ) {
        Ok(Some(facts)) => grimble_arch::analyze_history(&facts, arch),
        Ok(None) => {}
        Err(why) => grimble_arch::history_unavailable(&why, arch),
    }
}

/// The repo-relative files changed between the merge-base of `base` and `HEAD` and the work tree; empty without a `base` or when git cannot say.
fn changed_files(root: &std::path::Path, base: Option<&str>) -> BTreeSet<String> {
    let Some(base) = base else {
        tracing::debug!("no base ref; DUP004 has no changed set");
        return BTreeSet::new();
    };
    let diff = || -> Result<Vec<gob_git::ChangedPath>, gob_git::GitError> {
        let repo = gob_git::Repo::discover(root)?;
        let fork = repo.merge_base(base, "HEAD")?;
        let from = fork.map_or_else(
            || gob_git::TreeRef::Ref(base.to_owned()),
            gob_git::TreeRef::Oid,
        );
        repo.diff_names(&from, &gob_git::TreeRef::WorkTree)
    };
    match diff() {
        Ok(paths) => paths.into_iter().map(|c| c.path).collect(),
        Err(err) => {
            tracing::warn!(%err, base, "cannot diff against the base ref; DUP004 skipped");
            BTreeSet::new()
        }
    }
}

// frob:ticket 01M6F306HX30VY7VB0CMR46QSC
/// The `Cargo.lock` text at the merge-base of `base` and `HEAD` (empty when the lockfile did not exist there), or why it cannot be read.
fn base_lock(root: &std::path::Path, base: &str) -> Result<String, gob_git::GitError> {
    let repo = gob_git::Repo::discover(root)?;
    let fork = repo.merge_base(base, "HEAD")?;
    let rev = fork.map_or_else(|| base.to_owned(), |oid| oid.to_string());
    tracing::debug!(%base, %rev, "reading Cargo.lock at the vet base");
    let blob = repo.read_blob_at(&rev, "Cargo.lock")?;
    Ok(blob
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default())
}

// frob:ticket 01M5A63T4BZ3XH842F3RDFJ929
// frob:ticket 01M6F306HX30VY7VB0CMR46QSC
/// Run the VET rules over the repo's `Cargo.lock`, `grimble-vet.toml` (legacy `.grimble/vet.toml`), `.grimble/vet-meta.toml` and `.grimble/advisory-db`; with a `base` ref VET001 and VET003 diff against the lockfile at its merge-base with `HEAD`, without one (or when it cannot be read) they stay not applicable.
fn vet_report(
    root: &std::path::Path,
    base: Option<&str>,
    read: &dyn Fn(&str) -> Option<String>,
) -> VetPassReport {
    let base_text = base.and_then(|b| match base_lock(root, b) {
        Ok(text) => Some(text),
        Err(err) => {
            tracing::warn!(%err, base = b, "cannot read Cargo.lock at the base ref; VET001 and VET003 skipped");
            None
        }
    });
    let lock = read("Cargo.lock");
    let allowlist = grimble_vet::read_allowlist(read);
    let meta = read(".grimble/vet-meta.toml");
    let db = root.join(".grimble/advisory-db");
    let snapshot = if db.is_dir() {
        match grimble_vet::Snapshot::load(&db) {
            Ok(s) => Some(s),
            Err(err) => {
                tracing::warn!(%err, dir = %db.display(), "advisory snapshot unreadable; VET002 skipped");
                None
            }
        }
    } else {
        None
    };
    let report = grimble_vet::analyze(&grimble_vet::VetInput {
        lock: lock.as_deref(),
        allowlist: allowlist.as_deref(),
        snapshot: snapshot.as_ref(),
        base: base_text.as_deref(),
        meta: meta.as_deref(),
    });
    tracing::info!(
        findings = report.findings.len(),
        not_applicable = report.not_applicable.len(),
        "vet report computed"
    );
    report
}

// frob:ticket 01M5KDWHPF5YTVP64PYCXX0FRT
/// Run the CI and Dockerfile rules over the walk with the default `CiConfig` (uncached, so the files CI012 reads beyond the walk are never stale).
fn ci_report(entries: &[gob_walk::FileEntry], read: &dyn Fn(&str) -> Option<String>) -> CiReport {
    let files: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
    let report = grimble_ci::analyze(&CiInput {
        files: &files,
        read,
        config: &CiConfig::default(),
    });
    tracing::info!(
        findings = report.findings.len(),
        not_applicable = report.not_applicable.len(),
        "ci report computed"
    );
    report
}

/// Run the PATH rules over every Rust, Python, TypeScript and C# file of the walk (uncached).
fn path_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
    options: &grimble_lints::path::Options,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(
        grimble_lints::pass::analyze(&files, options),
        &sources::PATH,
    )
}

/// Run the TIME rules over every Rust and Python file of the walk (uncached).
fn time_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(grimble_lints::time_pass::analyze(&files), &sources::TIME)
}

/// Run PAIR001 over every TypeScript and JavaScript file of the walk (uncached).
fn pair_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(grimble_lints::pair_pass::analyze(&files), &sources::PAIR)
}

/// Run ERR001 to ERR003 over the Rust, Python, TypeScript and C# files of the walk (uncached).
fn err_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(grimble_lints::err_pass::analyze(&files), &sources::ERR)
}

/// Run RES001 over the TypeScript and JavaScript files of the walk (uncached).
fn res_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(grimble_lints::res_pass::analyze(&files), &sources::RES)
}

/// Run TYPING004 over the TypeScript files of the walk (cached by `reports`).
// frob:ticket 01M4D95Q9WWPDZH86CMBMAZEDQ
fn typing_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(
        grimble_lints::typing_pass::analyze(&files),
        &sources::TYPING,
    )
}

/// Run UNITY201, UNITY202, UNITY301 and UNITY302 over the walk (uncached).
// frob:ticket 01M5HGRWG7RDR3DTS7PT08HTWJ
fn unity_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    let setting_texts: Vec<(&str, String)> = entries
        .iter()
        .filter(|e| grimble_lints::unity_pass::is_project_settings(&e.path))
        .filter_map(|e| read(&e.path).map(|text| (e.path.as_str(), text)))
        .collect();
    let settings: Vec<grimble_lints::unity_pass::SettingsFile<'_>> = setting_texts
        .iter()
        .map(|(path, text)| grimble_lints::unity_pass::SettingsFile { path, text })
        .collect();
    src.finish(
        grimble_lints::unity_pass::analyze_all(&files, &settings),
        &sources::UNITY,
    )
}

/// Run COH002 and COH003 over every Rust, Python and TypeScript file of the walk (uncached).
fn coh_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
    opts: &CohPassOptions,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(crate::coh_pass::analyze(&files, opts), &sources::COH)
}

/// Run LOG001 and LOG002 over every supported-language file of the walk (the caller caches the result).
fn log_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
    opts: &crate::log::pass::LogOptions,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(crate::log::pass::analyze(&files, opts), &sources::LOG)
}

// frob:ticket 01M5HJNE91SN4N0MR8GHM30Z1Y
/// Run TESTQ001 to TESTQ003 over every test file of the walk (the caller caches the result).
fn testq_report(
    entries: &[gob_walk::FileEntry],
    read: &dyn Fn(&str) -> Option<String>,
    opts: crate::testq_pass::TestqOptions,
) -> PathReport {
    let src = Sources::gather(entries, read);
    let files = src.files();
    src.finish(crate::testq_pass::analyze(&files, opts), &sources::TESTQ)
}

// frob:ticket 01M5HJNE91SN4N0MR8GHM30Z1Y
/// The TESTQ report of the walk, from the cache when `digest` and the `TESTQ003` opt-in have it.
fn cached_testq_report(
    cx: &mut CollectCx<'_>,
    digest: &str,
    large_lines: u64,
    opts: crate::testq_pass::TestqOptions,
) -> PathReport {
    let kind = format!("testq-v1-cf{}", u8::from(opts.control_flow));
    let key = report_cache::key(&kind, digest, cx.cache.engine(), large_lines);
    if let Some(hit) = cx
        .cache
        .get_artifact(&key)
        .and_then(|b| report_cache::decode_path(&b))
    {
        tracing::info!(digest = %digest, "testq report reused from cache");
        return hit;
    }
    let testq = cx.core.with_content(|reader| {
        let reader = std::cell::RefCell::new(reader);
        testq_report(
            &cx.core.entries,
            &|p| reader.borrow_mut().read_text(p).ok(),
            opts,
        )
    });
    cx.cache
        .put_artifact(&key, &report_cache::encode_path(&testq));
    tracing::info!(digest = %digest, findings = testq.findings.len(), "testq report computed and cached");
    testq
}

// frob:ticket 01M6AW0G2F3JHWZ2YFA4Y7KVMW
/// The cache kind of the LOG report: it embeds a digest of the `[log]` table and of the atom catalogue, so a changed table or catalogue misses.
fn log_kind(opts: &crate::log::pass::LogOptions) -> String {
    let text = format!(
        "log-v2\u{1f}{}\u{1f}{}\u{1f}{}\u{1f}{}",
        crate::log::catalogue::Catalogue::builtin_digest(),
        opts.modules.join("\n"),
        opts.exempt.join("\n"),
        opts.extra_crates.join("\n")
    );
    format!("log-{}", gob_walk::Digest::of(text.as_bytes()))
}

// frob:ticket 01M6AW0G2F3JHWZ2YFA4Y7KVMW
/// The LOG report of the walk, from the cache when `digest` and the `[log]` table have it (the scan is the costliest warm stage).
fn cached_log_report(
    cx: &mut CollectCx<'_>,
    digest: &str,
    large_lines: u64,
    opts: &crate::log::pass::LogOptions,
) -> PathReport {
    let key = report_cache::key(&log_kind(opts), digest, cx.cache.engine(), large_lines);
    if let Some(hit) = cx
        .cache
        .get_artifact(&key)
        .and_then(|b| report_cache::decode_path(&b))
    {
        tracing::info!(digest = %digest, "log report reused from cache");
        return hit;
    }
    let log = cx.core.with_content(|reader| {
        let reader = std::cell::RefCell::new(reader);
        log_report(
            &cx.core.entries,
            &|p| reader.borrow_mut().read_text(p).ok(),
            opts,
        )
    });
    cx.cache
        .put_artifact(&key, &report_cache::encode_path(&log));
    tracing::info!(digest = %digest, findings = log.findings.len(), "log report computed and cached");
    log
}

/// The cache kind of the COH report: it embeds a digest of the vocabularies, so a changed `[coh]` misses.
fn coh_kind(opts: &CohPassOptions) -> String {
    // The version tag invalidates reports cached before COH003 joined the pass; the model's layers
    // are a function of the walk digest, which already keys the artifact.
    let mut text = String::from("coh001-v5\u{1f}");
    text.push_str(&opts.coh002.effect_calls.join("\n"));
    text.push('\u{1f}');
    text.push_str(&opts.coh002.trivial.join("\n"));
    text.push('\u{1f}');
    text.push_str(&opts.max_level_spread.to_string());
    text.push('\u{1f}');
    text.push_str(&opts.coh001.min_slice_statements.to_string());
    text.push('\u{1f}');
    text.push_str(&opts.coh001.trivial.join("\n"));
    text.push('\u{1f}');
    text.push_str(&opts.coh004.min_cluster_words.to_string());
    text.push('\u{1f}');
    text.push_str(&opts.coh004.stop_words.join("\n"));
    format!("coh-{}", gob_walk::Digest::of(text.as_bytes()))
}

/// The engine vocabulary of the built-in `unity` pack when `root` enables it, else `None`.
fn unity_vocab(root: &std::path::Path) -> Option<gob_ir::engine::EngineVocab> {
    let table = PacksTable::load(root).ok()?;
    if !table.enabled.iter().any(|id| id == "unity") {
        return None;
    }
    match gob_packs::unity::UnityPack::builtin() {
        Ok(pack) => Some(pack.vocab),
        Err(err) => {
            tracing::warn!(%err, "builtin unity pack failed to load; DEAD001 sees no engine roots");
            None
        }
    }
}

/// Run the architecture rules over the walk (graph built from the bound code, uncached).
// frob:ticket 01MB9EG7NZ769G7WM67N43JYD5
// frob:ticket 01MB9EGCWG5BJZZ8EYPWNPR9BV
// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
fn arch_report(
    root: &std::path::Path,
    entries: &[gob_walk::FileEntry],
    table: &GrimbleTable,
    read: &dyn Fn(&str) -> Option<String>,
    changed: &BTreeSet<String>,
    base_rev: Option<&str>,
    vocab: Option<&gob_ir::engine::EngineVocab>,
) -> ArchReport {
    let is_entry = |name: &str| vocab.is_some_and(|v| v.is_message(name));
    let code = grimble_bind::code::Code::build(root, entries);
    let graph = grimble_bind::edges::build_graph(root, &code);
    let mut deps = gob_symbols::CrateDeps::new(root);
    let crates: BTreeMap<String, String> = entries
        .iter()
        .filter_map(|e| deps.crate_of(&e.path).map(|c| (e.path.clone(), c)))
        .collect();
    let crate_dirs: BTreeSet<String> = crates.values().cloned().collect();
    let crate_edges = grimble_arch::manifest_edges(root, &mut deps, &crate_dirs);
    let mut report = grimble_arch::analyze(&ArchInput {
        graph: &graph,
        crates: &crates,
        crate_edges: &crate_edges,
        large_lines: usize::try_from(table.large_lines).unwrap_or(usize::MAX),
        dup_min_tokens: usize::try_from(table.dup_min_tokens).unwrap_or(usize::MAX),
        dup_min_occurrences: usize::try_from(table.dup_min_occurrences).unwrap_or(usize::MAX),
        read,
        dup_index: grimble_arch::dup_index_dir(root).as_deref(),
        changed,
        dup_scan: table.scan_enabled(),
        dup_owners: &table.dup_owners,
        dup_min_fn_tokens: usize::try_from(table.dup_min_fn_tokens).unwrap_or(usize::MAX),
        is_engine_entry: &is_entry,
    });
    grimble_arch::analyze_envy(&crate::envy_facts::envy_facts(&graph, read), &mut report);
    if let Some(rev) = base_rev {
        let read_base = crate::clone_alone_base::base_reader(root, rev);
        let facts = grimble_arch::clone_alone_facts(
            &graph,
            read,
            &read_base,
            usize::try_from(table.dup_min_tokens).unwrap_or(usize::MAX),
            changed,
        );
        grimble_arch::analyze_clone_alone(&facts, &mut report);
    }
    report
}

// frob:ticket 01M5KDWHPF5YTVP64PYCXX0FRT
/// Drop the native grimble-ci findings a bound tool (zizmor) also reported, one per tool finding.
///
/// Policy: the bound tool stage is authoritative for a (rule, file) pair, because the CI001, CI006,
/// CI007 and CI010 verdicts of `grimble-ci` are lexical fallbacks of the zizmor audits. Messages are
/// ignored when matching, since the two sources never agree on them; each tool finding hides at most
/// one native finding of its rule and file, the one whose start is nearest, so a tool finding on one
/// line cannot hide native findings elsewhere in the file. When the tool reports nothing for the
/// pair (or is absent) the native finding stands.
pub(crate) fn dedupe_ci(raw: Vec<Finding>, ci: &CiReport, files: &FileInterner) -> Vec<Finding> {
    let (tools, natives) = split_ci_findings(&raw, ci, files);
    let hidden = hidden_natives(&raw, &tools, &natives);
    if hidden.is_empty() {
        return raw;
    }
    raw.into_iter()
        .enumerate()
        .filter(|(i, _)| !hidden.contains(i))
        .map(|(_, f)| f)
        .collect()
}

/// The (rule, file) key of a finding.
type CiPair = (String, String);

/// The file path of a finding's span, empty when it has none.
fn finding_path(f: &Finding, files: &FileInterner) -> String {
    f.span
        .and_then(|s| files.path(s.file))
        .unwrap_or_default()
        .to_owned()
}

/// The start offset of a finding's span, 0 when it has none.
fn finding_start(f: &Finding) -> u32 {
    f.span.map_or(0, |s| u32::from(s.range.start()))
}

/// Per (rule, file): the start offsets of tool findings and the positions (in `raw`) of native ones.
fn split_ci_findings(
    raw: &[Finding],
    ci: &CiReport,
    files: &FileInterner,
) -> (BTreeMap<CiPair, Vec<u32>>, BTreeMap<CiPair, Vec<usize>>) {
    let is_ci = |f: &Finding| {
        grimble_ci::rules::METAS
            .iter()
            .any(|d| d.id == f.rule.as_str())
    };
    let mut tools: BTreeMap<CiPair, Vec<u32>> = BTreeMap::new();
    let mut natives: BTreeMap<CiPair, Vec<usize>> = BTreeMap::new();
    // One lookup per finding instead of a scan of every native verdict.
    let native_keys: BTreeSet<(&str, &str, &str)> = ci
        .findings
        .iter()
        .map(|n| (n.rule, n.file.as_str(), n.message.as_str()))
        .collect();
    for (i, f) in raw.iter().enumerate().filter(|(_, f)| is_ci(f)) {
        let path = finding_path(f, files);
        let is_native = native_keys.contains(&(f.rule.as_str(), path.as_str(), f.message.as_str()));
        let pair = (f.rule.as_str().to_owned(), path);
        if is_native {
            natives.entry(pair).or_default().push(i);
        } else {
            tools.entry(pair).or_default().push(finding_start(f));
        }
    }
    (tools, natives)
}

/// Each tool finding hides at most one native finding of its rule and file: the one nearest to it.
fn hidden_natives(
    raw: &[Finding],
    tools: &BTreeMap<CiPair, Vec<u32>>,
    natives: &BTreeMap<CiPair, Vec<usize>>,
) -> BTreeSet<usize> {
    let mut hidden: BTreeSet<usize> = BTreeSet::new();
    for (pair, starts) in tools {
        let Some(candidates) = natives.get(pair) else {
            continue;
        };
        let mut free: Vec<usize> = candidates.clone();
        for at in starts {
            let nearest = free
                .iter()
                .enumerate()
                .min_by_key(|(_, i)| finding_start(&raw[**i]).abs_diff(*at))
                .map(|(slot, _)| slot);
            if let Some(slot) = nearest {
                let i = free.remove(slot);
                tracing::info!(rule = %raw[i].rule, file = %pair.1, "native CI finding dropped: a bound tool reported the same rule nearby");
                hidden.insert(i);
            }
        }
    }
    hidden
}

/// Key under which a suppressed finding is remembered: rule, file, offset and message.
pub(crate) fn park_key(f: &Finding, files: &FileInterner) -> String {
    let (path, start) = f.span.map_or((String::new(), 0), |s| {
        (
            files.path(s.file).unwrap_or_default().to_owned(),
            u32::from(s.range.start()),
        )
    });
    format!("{}|{path}|{start}|{}", f.rule, f.message)
}

/// Re-intern the spans of `findings` (ids of the model file table) in the pipeline interner.
fn remap(findings: Vec<Finding>, from: &FileInterner, to: &mut FileInterner) -> Vec<Finding> {
    findings
        .into_iter()
        .map(|mut f| {
            if let Some(span) = f.span
                && let Some(path) = from.path(span.file)
            {
                f.span = Some(Span::new(to.intern(path), span.range));
            }
            f
        })
        .collect()
}

/// The architecture and PATH reports of the walk, from the cache when `digest` has them.
// frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
#[allow(
    clippy::too_many_lines,
    reason = "one cache lookup, compute and store block per report family"
)]
fn reports(
    cx: &mut CollectCx<'_>,
    digest: &str,
    table: &GrimbleTable,
    coh_opts: &CohPassOptions,
    path_opts: &grimble_lints::path::Options,
    changed: &BTreeSet<String>,
    base_rev: Option<&str>,
) -> (
    ArchReport,
    PathReport,
    PathReport,
    PathReport,
    PathReport,
    PathReport,
    PathReport,
    PathReport,
    PathReport,
) {
    // The architecture and PATH reports are pure in the same digest plus `large_lines`, so a
    // hit skips reading and parsing every file (~SNJ3PH5).
    let (started, engine) = (std::time::Instant::now(), cx.cache.engine().to_owned());
    // The DUP001 knobs change the arch report, so they are part of its key.
    // The changed set scopes DUP004, so its digest is part of the key too.
    let changed_digest = gob_walk::Digest::of(
        changed
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n")
            .as_bytes(),
    );
    // The unity pack roots engine messages for DEAD001, so enabling it changes the report.
    let vocab = unity_vocab(&cx.core.root);
    // DUP007 compares against the text at the base commit, so that commit is part of the key too.
    let arch_kind = format!(
        "arch-{}-{}-{changed_digest}-{}-{}-{}-{}",
        table.dup_min_tokens,
        table.dup_min_occurrences,
        table.dup_min_fn_tokens,
        u8::from(table.scan_enabled()),
        u8::from(vocab.is_some()),
        base_rev.unwrap_or("-")
    );
    let arch_key = report_cache::key(&arch_kind, digest, &engine, table.large_lines);
    // The allowed literals change the PATH report, so they are part of its key.
    let path_kind = format!("path:{}", path_opts.allowed.join("\u{1f}"));
    let path_key = report_cache::key(&path_kind, digest, &engine, table.large_lines);
    let arch_hit = cx
        .cache
        .get_artifact(&arch_key)
        .and_then(|b| report_cache::decode_arch(&b));
    let path_hit = cx
        .cache
        .get_artifact(&path_key)
        .and_then(|b| report_cache::decode_path(&b));
    let time_key = report_cache::key("time", digest, &engine, table.large_lines);
    let time_hit = cx
        .cache
        .get_artifact(&time_key)
        .and_then(|b| report_cache::decode_path(&b));
    let pair_key = report_cache::key("pair", digest, &engine, table.large_lines);
    let pair_hit = cx
        .cache
        .get_artifact(&pair_key)
        .and_then(|b| report_cache::decode_path(&b));
    let err_key = report_cache::key("err-v1", digest, &engine, table.large_lines);
    let err_hit = cx
        .cache
        .get_artifact(&err_key)
        .and_then(|b| report_cache::decode_path(&b));
    let res_key = report_cache::key("res-v1", digest, &engine, table.large_lines);
    let res_hit = cx
        .cache
        .get_artifact(&res_key)
        .and_then(|b| report_cache::decode_path(&b));
    let typing_key = report_cache::key("typing-v1", digest, &engine, table.large_lines);
    let typing_hit = cx
        .cache
        .get_artifact(&typing_key)
        .and_then(|b| report_cache::decode_path(&b));
    let unity_key = report_cache::key("unity", digest, &engine, table.large_lines);
    let unity_hit = cx
        .cache
        .get_artifact(&unity_key)
        .and_then(|b| report_cache::decode_path(&b));
    let coh_key = report_cache::key(&coh_kind(coh_opts), digest, &engine, table.large_lines);
    let coh_hit = cx
        .cache
        .get_artifact(&coh_key)
        .and_then(|b| report_cache::decode_path(&b));
    let pair_cached = pair_hit.is_some();
    let err_cached = err_hit.is_some();
    let res_cached = res_hit.is_some();
    let typing_cached = typing_hit.is_some();
    let unity_cached = unity_hit.is_some();
    let (arch_cached, path_cached, time_cached, coh_cached) = (
        arch_hit.is_some(),
        path_hit.is_some(),
        time_hit.is_some(),
        coh_hit.is_some(),
    );
    let (arch, path, time, pair, err, res, typing, unity, coh) = if let (
        Some(arch),
        Some(path),
        Some(time),
        Some(pair),
        Some(err),
        Some(res),
        Some(typing),
        Some(unity),
        Some(coh),
    ) = (
        arch_hit.clone(),
        path_hit.clone(),
        time_hit.clone(),
        pair_hit.clone(),
        err_hit.clone(),
        res_hit.clone(),
        typing_hit.clone(),
        unity_hit.clone(),
        coh_hit.clone(),
    ) {
        tracing::info!(digest = %digest, "architecture, path, time, pair, err, res, typing, unity and coh reports reused from cache");
        (arch, path, time, pair, err, res, typing, unity, coh)
    } else {
        // One reader for both passes: `Core::text` opens the repository per call, which on
        // a 20k-file walk is the dominant cost of the run.
        let (arch, arch_took, path, path_took, time, pair, err, res, typing, unity, coh) =
            cx.core.with_content(|reader| {
                let reader = std::cell::RefCell::new(reader);
                let read = |p: &str| reader.borrow_mut().read_text(p).ok();
                let started = std::time::Instant::now();
                let arch = arch_hit.unwrap_or_else(|| {
                    arch_report(
                        &cx.core.root,
                        &cx.core.entries,
                        table,
                        &read,
                        changed,
                        base_rev,
                        vocab.as_ref(),
                    )
                });
                let arch_took = started.elapsed();
                let started = std::time::Instant::now();
                let path =
                    path_hit.unwrap_or_else(|| path_report(&cx.core.entries, &read, path_opts));
                let path_took = started.elapsed();
                let time = time_hit.unwrap_or_else(|| time_report(&cx.core.entries, &read));
                let pair = pair_hit.unwrap_or_else(|| pair_report(&cx.core.entries, &read));
                let err = err_hit.unwrap_or_else(|| err_report(&cx.core.entries, &read));
                let res = res_hit.unwrap_or_else(|| res_report(&cx.core.entries, &read));
                let typing = typing_hit.unwrap_or_else(|| typing_report(&cx.core.entries, &read));
                let unity = unity_hit.unwrap_or_else(|| unity_report(&cx.core.entries, &read));
                let coh = coh_hit.unwrap_or_else(|| coh_report(&cx.core.entries, &read, coh_opts));
                (
                    arch, arch_took, path, path_took, time, pair, err, res, typing, unity, coh,
                )
            });
        if !arch_cached {
            cx.cache
                .put_artifact(&arch_key, &report_cache::encode_arch(&arch));
        }
        if !path_cached {
            cx.cache
                .put_artifact(&path_key, &report_cache::encode_path(&path));
        }
        if !time_cached {
            cx.cache
                .put_artifact(&time_key, &report_cache::encode_path(&time));
        }
        if !pair_cached {
            cx.cache
                .put_artifact(&pair_key, &report_cache::encode_path(&pair));
        }
        if !res_cached {
            cx.cache
                .put_artifact(&res_key, &report_cache::encode_path(&res));
        }
        if !err_cached {
            cx.cache
                .put_artifact(&err_key, &report_cache::encode_path(&err));
        }
        if !typing_cached {
            cx.cache
                .put_artifact(&typing_key, &report_cache::encode_path(&typing));
        }
        if !unity_cached {
            cx.cache
                .put_artifact(&unity_key, &report_cache::encode_path(&unity));
        }
        if !coh_cached {
            cx.cache
                .put_artifact(&coh_key, &report_cache::encode_path(&coh));
        }
        tracing::info!(
            ?arch_took,
            ?path_took,
            "architecture and path reports computed"
        );
        (arch, path, time, pair, err, res, typing, unity, coh)
    };
    cx.timing.push("architecture", started.elapsed(), false);
    cx.timing.push("path", std::time::Duration::ZERO, false);
    cx.timing.push("time", std::time::Duration::ZERO, false);
    cx.timing.push("pair", std::time::Duration::ZERO, false);
    cx.timing.push("err", std::time::Duration::ZERO, false);
    cx.timing.push("res", std::time::Duration::ZERO, false);
    cx.timing.push("unity", std::time::Duration::ZERO, false);
    cx.timing.push("coh", std::time::Duration::ZERO, false);
    (arch, path, time, pair, err, res, typing, unity, coh)
}

/// A repo group over the findings of one `grimble-lints` report (`pick` names it on the inputs).
fn report_group(
    id: &'static str,
    metas: Vec<&'static RuleMeta>,
    pick: fn(&GrimbleInputs) -> &PathReport,
) -> RepoGroup<Grimble> {
    RepoGroup::new(
        id,
        metas,
        move |s: &Snapshot<Grimble>, files: &mut FileInterner| {
            pick(&s.inputs)
                .findings
                .iter()
                .cloned()
                .filter_map(|f| f.into_finding(files))
                .collect()
        },
    )
    .counting(move |s| {
        pick(&s.inputs)
            .subjects
            .iter()
            .map(|(rule, n)| (*rule, *n))
            .collect()
    })
}

impl Product for Grimble {
    type Shared = GrimbleShared;
    type Inputs = GrimbleInputs;
    type Scope = NoScope;

    fn name(&self) -> &'static str {
        PRODUCT
    }

    // frob:ticket 01MB9EG9Y85T2W0C58F1GXEHBK
    // frob:ticket 01MBA149M5VES8X4V9A67005VJ
    #[allow(
        clippy::too_many_lines,
        reason = "one collect step assembling every report"
    )]
    fn collect(&self, cx: &mut CollectCx<'_>) -> Result<Collected<Self>, CheckError> {
        let mut languages: BTreeMap<String, usize> = BTreeMap::new();
        for e in &cx.core.entries {
            *languages
                .entry(language_tag(&e.path, &e.language).to_owned())
                .or_default() += 1;
        }
        let table = GrimbleTable::load(&cx.core.root)?;
        let overrides = RuleOverrides::load(
            &cx.core.root,
            cx.core
                .text(&gob_config::config_file_name(&cx.core.root, "grimble")),
        )?;
        for nested in crate::config::nested_roots(&cx.core.root)? {
            tracing::info!(dir = ?nested, "nested grimble.toml is a separate project; check it with its own root");
        }
        let baseline = gob_rules::Baseline::load(&cx.core.root).map_err(|e| {
            CheckError::Config(gob_config::ConfigError::Invalid {
                table: "baseline".to_owned(),
                message: e.to_string(),
            })
        })?;
        baseline
            .check_known("grimble", |id| registry().by_id(id).is_some())
            .map_err(|e| {
                CheckError::Config(gob_config::ConfigError::Invalid {
                    table: "baseline".to_owned(),
                    message: e.to_string(),
                })
            })?;
        if table.strict {
            tracing::warn!(
                "[grimble] strict is deprecated and has no effect: every grimble rule is an Error (rules.md 6.1.6)"
            );
        }
        for id in overrides.unknown_ids(|id| registry().iter().any(|m| m.id == id)) {
            tracing::warn!(rule = id, "[rules] names no grimble rule; ignored here");
        }
        let model = read_models(&cx.core.root, &cx.core.entries, &table, &mut |p| {
            cx.core.bytes(p)
        });
        let weakened = crate::weaken::collect(
            &cx.core.root,
            &model,
            &table,
            &overrides,
            &cx.core.entries,
            &baseline,
        );
        let started = std::time::Instant::now();
        let mut view = ModelView::build(&model);
        // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
        // A lapsed accept (no exit, date passed, ticket not open) silences nothing; the ledger is read only when one rests on a ticket.
        let tickets = if view
            .exceptions
            .iter()
            .any(|e| e.kind == "accept" && e.ticket.is_some())
        {
            grimble_bind::tickets::Tickets::read(
                &cx.core.root,
                &crate::config::ledger_dir(&cx.core.root),
                &view
                    .exceptions
                    .iter()
                    .filter(|e| e.kind == "accept")
                    .filter_map(|e| e.ticket.as_deref().map(|t| t.trim().to_owned()))
                    .collect(),
            )
        } else {
            grimble_bind::tickets::Tickets::unavailable()
        };
        view.settle(
            gob_time::Clock::today(&gob_time::SystemClock::pin()),
            &tickets,
        );
        let view = Arc::new(view);
        cx.timing.push("model", started.elapsed(), true);
        let started = std::time::Instant::now();
        let digest = bind_cache::digest(&cx.core.root, &cx.core.entries, &table);
        let key = bind_cache::key(&digest, cx.cache.engine());
        let cached = cx
            .cache
            .get_artifact(&key)
            .and_then(|b| BindSummary::decode(&b));
        let bind_cached = cached.is_some();
        let binding = if let Some(summary) = cached {
            tracing::info!(digest = %digest, rows = summary.bindings.len(), "binding reused from cache");
            summary
        } else {
            let summary = BindSummary::of(&bind_models(
                &cx.core.root,
                &cx.core.entries,
                &model,
                &table,
            ));
            cx.cache.put_artifact(&key, &summary.encode());
            tracing::info!(digest = %digest, rows = summary.bindings.len(), "binding computed and cached");
            summary
        };
        cx.timing.push("binding", started.elapsed(), true);
        let coh_table = CohTable::load(&cx.core.root)?;
        let coh_opts = CohPassOptions {
            coh001: CohOptions::from(&coh_table),
            coh002: Coh002Options::from(&coh_table),
            coh004: Coh004Options::from(&coh_table),
            max_level_spread: u32::try_from(coh_table.max_level_spread).unwrap_or(u32::MAX),
            model: ModelLayers::from_model(&model),
        };
        let started = std::time::Instant::now();
        let changed = changed_files(&cx.core.root, self.base.as_deref());
        let base_rev = crate::clone_alone_base::base_rev(&cx.core.root, self.base.as_deref());
        cx.timing.push("base-diff", started.elapsed(), false);
        let started = std::time::Instant::now();
        let path_opts = PathTable::load(&cx.core.root)?.options();
        let (mut arch, path, time, pair, err, res, typing, unity, coh) = reports(
            cx,
            &digest,
            &table,
            &coh_opts,
            &path_opts,
            &changed,
            base_rev.as_deref(),
        );
        cx.timing.push("reports", started.elapsed(), false);
        let started = std::time::Instant::now();
        // HIST004 is a taste call: it runs only when the project sets a `[rules.HIST004]` severity.
        let bug_hotspot = overrides.severity.contains_key(grimble_arch::HIST_BUG);
        let hist_opts = crate::config::HistoryTable::load(&cx.core.root)?.options();
        attach_history(
            cx,
            &digest,
            &model,
            self.base.as_deref(),
            bug_hotspot,
            &hist_opts,
            &mut arch,
        );
        cx.timing.push("history", started.elapsed(), false);
        let started = std::time::Instant::now();
        grimble_arch::analyze_nodes(&crate::stab_facts::stab_facts(&model), &mut arch);
        cx.timing.push("stability", started.elapsed(), false);
        let log_table = LogTable::load(&cx.core.root)?;
        let log_opts = crate::log::pass::LogOptions {
            modules: log_table.modules,
            exempt: log_table.exempt,
            extra_crates: log_table.extra_crates,
        };
        let started = std::time::Instant::now();
        let log = cached_log_report(cx, &digest, table.large_lines, &log_opts);
        cx.timing.push("log", started.elapsed(), false);
        // TESTQ003 is a taste call: it runs only when the project sets a `[rules.TESTQ003]` severity.
        let testq_opts = crate::testq_pass::TestqOptions {
            control_flow: overrides.severity.contains_key(crate::testq_pass::TESTQ003),
        };
        let started = std::time::Instant::now();
        let testq = cached_testq_report(cx, &digest, table.large_lines, testq_opts);
        cx.timing.push("testq", started.elapsed(), false);
        let started = std::time::Instant::now();
        let ci = cx.core.with_content(|reader| {
            let reader = std::cell::RefCell::new(reader);
            ci_report(&cx.core.entries, &|p| reader.borrow_mut().read_text(p).ok())
        });
        cx.timing.push("ci", started.elapsed(), false);
        let started = std::time::Instant::now();
        let vet = cx.core.with_content(|reader| {
            let reader = std::cell::RefCell::new(reader);
            vet_report(&cx.core.root, self.base.as_deref(), &|p| {
                reader.borrow_mut().read_text(p).ok()
            })
        });
        cx.timing.push("vet", started.elapsed(), false);
        let pack = pack_report(&cx.core.root)?;
        {
            let mut trace = self.trace.lock().unwrap_or_else(PoisonError::into_inner);
            trace.view = Some(Arc::clone(&view));
            trace.weakened = weakened;
            trace.languages = languages;
            trace.bindings.clone_from(&binding.bindings);
            trace.plan.clone_from(&binding.plan);
            trace.bind_cached = bind_cached;
            trace.cells.clone_from(&binding.cells);
            trace.matrix.clone_from(&binding.matrix);
            trace.not_applicable = binding
                .not_applicable
                .iter()
                .chain(&arch.not_applicable)
                .chain(&ci.not_applicable)
                .chain(&vet.not_applicable)
                .chain(&path.not_applicable)
                .chain(&time.not_applicable)
                .chain(&pair.not_applicable)
                .chain(&err.not_applicable)
                .chain(&res.not_applicable)
                .chain(&typing.not_applicable)
                .chain(&unity.not_applicable)
                .chain(&coh.not_applicable)
                .chain(&log.not_applicable)
                .chain(&testq.not_applicable)
                .map(|(rule, why)| ((*rule).to_owned(), why.clone()))
                .collect();
        }
        Ok(Collected {
            shared: GrimbleShared {
                model_files: model.files.len(),
            },
            inputs: GrimbleInputs {
                model,
                view,
                binding,
                arch,
                ci,
                vet,
                path,
                time,
                pair,
                err,
                res,
                typing,
                unity,
                coh,
                log,
                testq,
                pack,
                overrides,
                baseline,
            },
            findings: Vec::new(),
        })
    }

    // frob:ticket 01M99T2VGWB685GGBF3FC71CX0
    fn defers_unknown_only(&self) -> bool {
        // The grimble-websec pack's ids are known only once it is enabled and compiled.
        true
    }

    // frob:ticket 01M99T2VGWB685GGBF3FC71CX0
    fn join_external(
        &self,
        snap: &Snapshot<Self>,
        files: &mut FileInterner,
        _timing: &mut gob_check::Timing,
    ) -> gob_check::External {
        let packs = crate::websec_run::external(snap, files);
        crate::project_rules::join(packs, snap, files)
    }

    fn rule_set(&self) -> RuleSet<Self> {
        let mut set = RuleSet::new();
        for def in grimble_model::rules::METAS
            .iter()
            .chain(grimble_bind::rules::METAS)
            .chain(grimble_arch::rules::METAS)
            .chain(grimble_ci::rules::METAS)
            .chain(grimble_vet::rules::METAS)
            .chain(grimble_capabilities::rules::METAS)
            .chain(grimble_lints::rules::METAS)
            .chain(crate::rules::METAS)
            .copied()
        {
            set = set.stage_when(def, move |p, snap| inapplicable(p, snap, def));
        }
        set
    }

    fn file_checks(&self) -> Vec<Arc<dyn FileCheck<Self>>> {
        Vec::new()
    }

    #[allow(clippy::too_many_lines)] // one flat list of repo groups; splitting would only scatter it
    fn repo_groups(&self) -> Vec<RepoGroup<Self>> {
        let mut metas = model_metas();
        metas.extend(directive_metas());
        let ids: Vec<&'static str> = metas.iter().map(|m| m.id).collect();
        vec![
            RepoGroup::new(
                "repo:model",
                metas,
                |s: &Snapshot<Self>, files: &mut FileInterner| {
                    let table = file_table(&s.inputs.model);
                    remap(check_model(&s.inputs.model), &table, files)
                },
            )
            .counting(move |s| {
                if s.shared.model_files == 0 {
                    return Vec::new();
                }
                ids.iter().map(|id| (*id, s.shared.model_files)).collect()
            }),
            RepoGroup::new(
                "repo:binding",
                binding_metas(),
                |s: &Snapshot<Self>, files: &mut FileInterner| {
                    s.inputs
                        .binding
                        .findings
                        .iter()
                        .cloned()
                        .filter_map(|f| f.into_finding(files))
                        .collect()
                },
            )
            .counting(|s| {
                s.inputs
                    .binding
                    .subjects
                    .iter()
                    .map(|(rule, n)| (*rule, *n))
                    .collect()
            }),
            RepoGroup::new(
                "repo:arch",
                arch_metas(),
                |s: &Snapshot<Self>, files: &mut FileInterner| {
                    s.inputs
                        .arch
                        .findings
                        .iter()
                        .cloned()
                        .filter_map(|f| f.into_finding(files))
                        .collect()
                },
            )
            .counting(|s| {
                s.inputs
                    .arch
                    .subjects
                    .iter()
                    .map(|(rule, n)| (*rule, *n))
                    .collect()
            }),
            RepoGroup::new(
                "repo:ci",
                ci_metas(),
                |s: &Snapshot<Self>, files: &mut FileInterner| {
                    s.inputs
                        .ci
                        .findings
                        .iter()
                        .cloned()
                        .filter_map(|f| f.into_finding(files))
                        .collect()
                },
            )
            .counting(|s| {
                s.inputs
                    .ci
                    .subjects
                    .iter()
                    .map(|(rule, n)| (*rule, *n))
                    .collect()
            }),
            RepoGroup::new(
                "repo:vet",
                vet_metas(),
                |s: &Snapshot<Self>, files: &mut FileInterner| {
                    s.inputs
                        .vet
                        .findings
                        .iter()
                        .cloned()
                        .filter_map(|f| f.into_finding(files))
                        .collect()
                },
            )
            .counting(|s| {
                s.inputs
                    .vet
                    .subjects
                    .iter()
                    .map(|(rule, n)| (*rule, *n))
                    .collect()
            }),
            report_group("repo:path", path_metas(), |i| &i.path),
            report_group("repo:time", time_metas(), |i| &i.time),
            report_group("repo:pair", pair_metas(), |i| &i.pair),
            report_group("repo:err", err_metas(), |i| &i.err),
            report_group("repo:res", res_metas(), |i| &i.res),
            report_group("repo:typing", typing_metas(), |i| &i.typing),
            report_group("repo:unity", unity_metas(), |i| &i.unity),
            report_group("repo:coh", coh_metas(), |i| &i.coh),
            report_group("repo:log", log_metas(), |i| &i.log),
            report_group("repo:testq", testq_metas(), |i| &i.testq),
            pack_group(),
        ]
    }

    fn applicable(&self, snap: &Snapshot<Self>, meta: &RuleMeta) -> bool {
        !snap.inputs.binding.not_applicable.contains_key(meta.id)
            && !snap.inputs.arch.not_applicable.contains_key(meta.id)
            && !snap.inputs.ci.not_applicable.contains_key(meta.id)
            && !snap.inputs.vet.not_applicable.contains_key(meta.id)
            && !snap.inputs.path.not_applicable.contains_key(meta.id)
            && !snap.inputs.time.not_applicable.contains_key(meta.id)
            && !snap.inputs.pair.not_applicable.contains_key(meta.id)
            && !snap.inputs.err.not_applicable.contains_key(meta.id)
            && !snap.inputs.res.not_applicable.contains_key(meta.id)
            && !snap.inputs.typing.not_applicable.contains_key(meta.id)
            && !snap.inputs.unity.not_applicable.contains_key(meta.id)
            && !snap.inputs.coh.not_applicable.contains_key(meta.id)
            && !snap.inputs.log.not_applicable.contains_key(meta.id)
            && !snap.inputs.testq.not_applicable.contains_key(meta.id)
    }

    // frob:ticket 01M6F306HX30VY7VB0CMR46QSC
    // frob:ticket 01MAP8ZKC0SYBHRRCYCEK7SKWA
    fn repo_digest(&self, snap: &Snapshot<Self>) -> Vec<u8> {
        // The vet report depends on the base ref's lockfile, which the walked files do not carry,
        // so the cached repo:vet group must be keyed on what the pass found.
        let mut key = b"grimble/model/1".to_vec();
        key.extend_from_slice(format!("{:?}", snap.inputs.vet).as_bytes());
        // frob:ticket 01MAP8ZKC0SYBHRRCYCEK7SKWA
        // The flow approval gate judges new flows against the base commit, which the walk does not carry.
        key.extend_from_slice(
            grimble_bind::flow_approval::base_fingerprint(&snap.core.root).as_bytes(),
        );
        key
    }

    fn bound_exceptions(&self, snap: &Snapshot<Self>) -> Vec<BoundException> {
        snap.inputs
            .view
            .bound()
            .iter()
            .map(|(_, b)| (*b).clone())
            .collect()
    }

    fn before_exceptions(
        &self,
        snap: &Snapshot<Self>,
        files: &FileInterner,
        raw: Vec<Finding>,
    ) -> Vec<Finding> {
        let mut raw = dedupe_ci(raw, &snap.inputs.ci, files);
        snap.inputs.overrides.apply(&mut raw);
        raw
    }

    // frob:ticket 01MA13SGZD7RE6R7A38659JDHZ
    fn after_exceptions(
        &self,
        snap: &Snapshot<Self>,
        files: &FileInterner,
        bounds: &[BoundException],
        mut resolved: Resolved,
    ) -> Resolved {
        let rows = snap.inputs.view.bound();
        let ctx = ExceptionCtx { files };
        // EXC016: an accept never parks an Unresolved finding.
        // frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
        // Unless the tightest covering accept is a vouch (a fitting `reason=` and an `at=` site on
        // a vouchable rule, shared gob-rules vouch), which then parks it like frob-obligations does.
        let (kept_back, mut parked): (Vec<_>, Vec<_>) =
            resolved.suppressed.into_iter().partition(|(f, e)| {
                f.severity == Severity::Unresolved
                    && e.kind == ExceptionKind::Accept
                    && !tightest_cover(&snap.inputs.view, &rows, f, ctx)
                        .is_some_and(|i| snap.inputs.view.exceptions[i].vouches)
            });
        resolved
            .findings
            .extend(kept_back.into_iter().map(|(f, _)| f));
        let mut parks = BTreeMap::new();
        for (f, _) in &parked {
            if let Some(i) = tightest_cover(&snap.inputs.view, &rows, f, ctx) {
                parks.insert(
                    park_key(f, files),
                    snap.inputs.view.exceptions[i].id.clone(),
                );
            }
        }
        // frob:ticket 01M8MA2XQW5MY4JRABF39CKVKD
        // CAP009: a live accept of a non-capability rule that parked nothing is dead policy.
        let today = gob_time::Clock::today(&gob_time::SystemClock::pin());
        let used: BTreeSet<&str> = parks.values().map(String::as_str).collect();
        // frob:ticket 01M9ZS7Y3X3FTAXK25GNHG4F3T
        // CAP007: an accept of a non-capability rule whose exit fired (or never existed) no longer silences.
        for e in &snap.inputs.view.exceptions {
            if let Some(why) = &e.lapsed {
                resolved.findings.push(Finding::new(
                    "CAP007".parse().expect("rule id"),
                    Severity::Error,
                    None,
                    format!(
                        "`accept {}` on `{}` at {}:{} {why}",
                        e.rule, e.on, e.file, e.line
                    ),
                    &format!("exception/{}/lapsed/{}", e.rule, e.id),
                ));
            }
        }
        for e in &snap.inputs.view.exceptions {
            let live = e
                .until
                .as_deref()
                .and_then(|u| u.parse::<gob_time::Day>().ok())
                .is_some_and(|u| today <= u);
            if e.kind == "accept"
                && e.bound.is_some()
                && live
                && !grimble_model::check::is_cap_exception_rule(&e.rule)
                && !used.contains(e.id.as_str())
            {
                resolved.findings.push(Finding::new(
                    "CAP009".parse().expect("rule id"),
                    Severity::Error,
                    None,
                    format!(
                        "`accept {}` on `{}` at {}:{} silenced nothing; remove it, or fix the rule or target it names",
                        e.rule, e.on, e.file, e.line
                    ),
                    &format!("exception/{}/unused", e.rule),
                ));
            }
        }
        // The baseline mutes decided Errors only (Unresolved is never baselined), and never a rule that refuses it.
        let (unmutable, mutable): (Vec<Finding>, Vec<Finding>) = resolved
            .findings
            .into_iter()
            .partition(|f| never_baselined(f.rule.as_str()));
        let (mut live, baselined) = snap.inputs.baseline.mute(mutable, |f| {
            f.span
                .and_then(|s| files.path(s.file))
                .unwrap_or_default()
                .to_owned()
        });
        live.extend(unmutable);
        resolved.findings = live;
        tracing::info!(
            suppressed = parked.len(),
            baselined = baselined.len(),
            exceptions = bounds.len(),
            "grimble exceptions applied"
        );
        parked.extend(baselined);
        self.trace
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .parks = parks;
        Resolved {
            findings: resolved.findings,
            suppressed: parked,
        }
    }
}

/// The index (into `view.exceptions`) of the accept that covers `f` most tightly.
///
/// Equal widths break the tie the fail-closed way: an accept that does not vouch beats one that
/// does (so a vouch never wins a tie it could use to park), then the lowest exception id decides, so
/// the answer never depends on iteration order.
// frob:ticket 01MAF85RD0BKYCTESZPGVJKC8G
pub(crate) fn tightest_cover(
    view: &crate::model_view::ModelView,
    rows: &[(usize, &BoundException)],
    f: &Finding,
    ctx: ExceptionCtx<'_>,
) -> Option<usize> {
    rows.iter()
        .filter(|(_, b)| b.covers(f, &ctx))
        .min_by_key(|(i, b)| {
            let e = &view.exceptions[*i];
            (b.width(), e.vouches, e.id.as_str())
        })
        .map(|(i, _)| *i)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gob_text::{TextRange, TextSize};

    /// The LOG cache kind embeds the catalogue digest, so a catalogue change misses stale reports.
    #[test]
    fn log_kind_is_keyed_on_the_catalogue_digest() {
        let opts = crate::log::pass::LogOptions::default();
        let with_digest = log_kind(&opts);
        let without = format!("log-{}", gob_walk::Digest::of(b"log-v2\x1f\x1f\x1f\x1f"));
        assert_ne!(with_digest, without);
        assert_eq!(with_digest, log_kind(&opts));
    }

    // frob:tests crates/grimble-check/src/product.rs::history_anchor
    // frob:ticket 01MBA8SZSTJNVBDGK96YY36KJ5
    /// Outside a git repository the history has no anchor, so nothing is cached under a made-up key.
    #[test]
    fn no_repository_gives_no_history_anchor() {
        let dir = tempfile::tempdir().expect("tempdir");
        assert_eq!(history_anchor(dir.path(), None), None);
    }

    // frob:tests crates/grimble-check/src/product.rs::attach_history
    // frob:ticket 01MBA8SZSTJNVBDGK96YY36KJ5
    /// The history verdicts survive the report cache unchanged, so a replay equals a fresh run.
    #[test]
    fn history_verdicts_round_trip_through_the_report_cache() {
        let mut fresh = ArchReport::default();
        grimble_arch::history_unavailable("no git here", &mut fresh);
        let replay =
            report_cache::decode_arch(&report_cache::encode_arch(&fresh)).expect("decodes");
        assert_eq!(replay.not_applicable, fresh.not_applicable);
        assert!(replay.findings.is_empty() && replay.subjects.is_empty());
    }

    /// A finding of `rule` in `file` at byte `at` with `message`.
    fn finding(
        files: &mut FileInterner,
        rule: &str,
        file: &str,
        at: u32,
        message: &str,
    ) -> Finding {
        let span = Span::new(
            files.intern(file),
            TextRange::new(TextSize::new(at), TextSize::new(at + 1)),
        );
        Finding::new(
            rule.parse().expect("rule id"),
            Severity::Error,
            Some(span),
            message,
            file,
        )
    }

    /// A native report holding one `rule` finding in `file`.
    fn native(rule: &'static str, file: &str, message: &str) -> CiReport {
        let mut report = CiReport::default();
        report.findings.push(grimble_ci::Verdict {
            rule,
            severity: Severity::Error,
            file: file.to_owned(),
            range: (10, 11),
            message: message.to_owned(),
            reason: None,
            anchor: file.to_owned(),
        });
        report
    }

    /// A tool and a native finding of one rule and file are reported once, whatever their lines; other pairs stand.
    // frob:ticket 01M5KDWHPF5YTVP64PYCXX0FRT
    // frob:tests crates/grimble-check/src/product.rs::dedupe_ci
    #[test]
    fn tool_finding_wins_over_native_for_the_same_rule_and_file() {
        let mut files = FileInterner::new();
        let wf = ".github/workflows/ci.yml";
        let ci = native("CI001", wf, "lexical");
        let raw = vec![
            finding(&mut files, "CI001", wf, 10, "lexical"),
            finding(&mut files, "CI001", wf, 99, "zizmor says"),
            finding(&mut files, "CI006", wf, 10, "lexical other rule"),
        ];
        let out = dedupe_ci(raw, &ci, &files);
        let msgs: Vec<&str> = out.iter().map(|f| f.message.as_str()).collect();
        assert_eq!(msgs, ["zizmor says", "lexical other rule"]);
    }

    /// With no tool finding the native one stands.
    // frob:ticket 01M5KDWHPF5YTVP64PYCXX0FRT
    // frob:tests crates/grimble-check/src/product.rs::dedupe_ci
    #[test]
    fn native_finding_stands_without_a_tool_finding() {
        let mut files = FileInterner::new();
        let wf = ".github/workflows/ci.yml";
        let ci = native("CI001", wf, "lexical");
        let raw = vec![finding(&mut files, "CI001", wf, 10, "lexical")];
        assert_eq!(dedupe_ci(raw, &ci, &files).len(), 1);
    }

    /// One tool finding hides only the nearest native finding of its rule and file, not every one.
    // frob:ticket 01M5KDWHPF5YTVP64PYCXX0FRT
    // frob:tests crates/grimble-check/src/product.rs::dedupe_ci
    #[test]
    fn a_tool_finding_hides_only_the_nearest_native_finding() {
        let mut files = FileInterner::new();
        let wf = ".github/workflows/ci.yml";
        let mut ci = native("CI001", wf, "first lexical");
        ci.findings
            .extend(native("CI001", wf, "second lexical").findings);
        let raw = vec![
            finding(&mut files, "CI001", wf, 10, "first lexical"),
            finding(&mut files, "CI001", wf, 500, "second lexical"),
            finding(&mut files, "CI001", wf, 480, "zizmor says"),
        ];
        let out = dedupe_ci(raw, &ci, &files);
        let msgs: Vec<&str> = out.iter().map(|f| f.message.as_str()).collect();
        assert_eq!(msgs, ["first lexical", "zizmor says"]);
    }
}
